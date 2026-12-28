//! The work of OTA requests and of queries a device sends on its own (zigbee2mqtt
//! `otaUpdate`), run on a [`Worker`] in a task of its own.

use std::path::Path;
use std::time::Duration;

use anyhow::{Context, Result, anyhow};
use serde_json::{Value as Json, json};

use super::{
    Current, DataSettings, ImageSource, OtaReply, Session, Source, Transfer, UpdateState, Worker,
    ota_endpoint,
};
use devices::{Action, ZclAction, ZclOptions};
use model::database::Change;
use model::util::{FileWrite, now_ms};
use protocol::ota::{cmd, status};
use protocol::types::Ieee;
use protocol::zcl::SendPolicy;
use zigbee::OtaFrame;

fn merge(a: &mut Json, b: Json) {
    if let (Json::Object(a), Json::Object(b)) = (a, b) {
        a.extend(b);
    }
}

/// Why an OTA request failed. `z2m/` words it as zigbee2mqtt's `otaUpdate.ts` does, with the
/// device's name.
#[derive(Debug, thiserror::Error)]
pub enum OtaError {
    #[error("device not found")]
    DeviceNotFound,
    /// The device's definition has no OTA, and the request gives no image.
    #[error("OTA updates are not supported")]
    NotSupported,
    #[error("an OTA update or check is in progress")]
    InProgress,
    #[error("no OTA update in progress")]
    NothingToAbort,
    #[error("check failed: {0:#}")]
    CheckFailed(anyhow::Error),
    #[error("no image available")]
    NoImage,
    #[error("update failed: {0:#}")]
    UpdateFailed(anyhow::Error),
    #[error("unknown OTA request '{0}'")]
    UnknownRequest(String),
    #[error("invalid payload")]
    InvalidPayload,
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

/// What the answer to a device's own query does.
pub(super) enum QueryAnswer {
    /// Runs the scheduled update from `Source`
    Scheduled(Source),
    /// Checks for an update first (an automatic check)
    Check,
    /// Only `NO_IMAGE_AVAILABLE`
    NoImage,
}

impl Worker {
    pub(super) async fn handle_check(
        &self,
        ieee: Ieee,
        source: &Source,
        mut session: Session,
    ) -> Result<OtaReply, OtaError> {
        let device_name = self.cx.friendly_name(ieee);
        tracing::info!("Checking if OTA update available for '{device_name}'");
        let result = self
            .check(ieee, source, &mut session)
            .await
            .map_err(OtaError::CheckFailed)?;
        tracing::info!(
            "{}OTA update available for '{device_name}'",
            if result.available { "" } else { "No " }
        );
        self.publish_update(ieee, UpdateState::Checked(&result), None, None);
        let _ = self.checked.send(ieee).await;
        Ok(OtaReply::Checked {
            available: result.available,
            downgrade: source.downgrade,
            source: result.meta.as_ref().map(|m| m.url.clone()),
            release_notes: result.meta.as_ref().and_then(|m| m.release_notes.clone()),
        })
    }

    pub(super) async fn handle_update(
        &self,
        ieee: Ieee,
        image: ImageSource,
        downgrade: bool,
        supports_ota: bool,
        transfer: &Transfer,
        mut session: Session,
    ) -> Result<OtaReply, OtaError> {
        let source = Source {
            url: self.update_source(ieee, image, supports_ota).await?,
            downgrade,
        };
        let device_name = self.cx.friendly_name(ieee);
        tracing::info!(
            "OTA updating '{device_name}' to {} firmware",
            if downgrade { "previous" } else { "latest" }
        );
        let from_build = self.read_build_id(ieee, Some(SendPolicy::Immediate)).await;
        let settings = self.data_settings(transfer);
        match self
            .update(ieee, &source, settings, &mut session, None)
            .await
        {
            Ok((from, Some(to))) => {
                tracing::info!("Finished update of '{device_name}'");
                let mut from_json = json!({"file_version": from});
                let mut to_json = json!({"file_version": to});
                merge(&mut from_json, from_build);
                merge(&mut to_json, self.read_build_id(ieee, None).await);
                Ok(OtaReply::Updated {
                    from: from_json,
                    to: to_json,
                })
            }
            Ok((_, None)) => Err(OtaError::NoImage),
            Err(e) => {
                self.publish_update(ieee, UpdateState::Available, None, None);
                tracing::debug!("OTA update of '{device_name}' failed ({e:#})");
                Err(OtaError::UpdateFailed(e))
            }
        }
    }

    /// herdsman `scheduleOta`: the update runs on the device's next Query Next Image Request.
    pub(super) async fn schedule(
        &self,
        ieee: Ieee,
        image: ImageSource,
        downgrade: bool,
        supports_ota: bool,
    ) -> Result<OtaReply, OtaError> {
        let source = Source {
            url: self.update_source(ieee, image, supports_ota).await?,
            downgrade,
        };
        let dev = self.device(ieee)?;
        ota_endpoint(&dev)?;
        let url = source.url.clone();
        // herdsman `scheduleOta` doesn't `save()`
        let replaced = self.cx.update_device(ieee, Change::Volatile, |d| {
            d.scheduled_ota.replace(source).is_some()
        });
        if replaced == Some(true) {
            tracing::info!(
                "Previously scheduled OTA update for '{ieee}' was cancelled in favor of new schedule request"
            );
        }
        tracing::info!("Scheduled OTA update for '{ieee}' on next request from device");
        self.publish_update(ieee, UpdateState::Scheduled, None, None);
        Ok(OtaReply::Scheduled { url })
    }

    /// The answer to a Query Next Image Request a device sent on its own (zigbee2mqtt
    /// `onZigbeeEvent`).
    pub(super) async fn answer_device_query(
        &self,
        ieee: Ieee,
        frame: OtaFrame,
        answer: QueryAnswer,
        mut session: Session,
    ) -> Result<()> {
        let dev = self.device(ieee)?;
        let name = self.cx.friendly_name(ieee);
        tracing::debug!("Device '{name}' requested OTA");
        let extra = self.cx.definition_for(&dev).and_then(|d| d.ota.clone());
        match (answer, extra) {
            (QueryAnswer::Scheduled(source), _) => {
                self.run_scheduled(ieee, &name, &source, frame, &mut session)
                    .await;
                return Ok(());
            }
            (QueryAnswer::Check, Some(extra)) => match Current::parse(&frame.payload) {
                Ok(current) => match self
                    .check_current(&Source::default(), &current, &dev, &extra)
                    .await
                {
                    Ok(check) => {
                        if check.available {
                            tracing::info!("OTA update available for '{name}'");
                        }
                        self.publish_update(ieee, UpdateState::Checked(&check), None, None);
                    }
                    Err(e) => {
                        tracing::debug!(
                            "Failed to check if OTA update available for '{name}' ({e:#})"
                        );
                        self.publish_update(ieee, UpdateState::Idle, None, None);
                    }
                },
                Err(e) => tracing::debug!("Invalid OTA query of '{name}': {e:#}"),
            },
            _ => {}
        }
        // stops the device from requesting OTAs
        self.send(
            &dev,
            frame.endpoint,
            cmd::QUERY_NEXT_IMAGE_RESPONSE,
            Some(frame.tsn),
            vec![status::NO_IMAGE_AVAILABLE],
            None,
        )
        .await?;
        tracing::debug!("Responded to OTA request of '{name}' with 'NO_IMAGE_AVAILABLE'");
        Ok(())
    }

    /// The scheduled update, answering the device's query `frame`. It stays scheduled until an
    /// update succeeds (herdsman), so a failed one is retried on the next query.
    async fn run_scheduled(
        &self,
        ieee: Ieee,
        name: &str,
        source: &Source,
        frame: OtaFrame,
        session: &mut Session,
    ) {
        tracing::info!("Updating '{name}' to latest firmware");
        let settings = self.data_settings(&Transfer::default());
        match self
            .update(ieee, source, settings, session, Some(frame))
            .await
        {
            Ok((_, Some(_))) => tracing::info!("Finished update of '{name}'"),
            Ok((_, None)) => {
                tracing::info!("No OTA image currently available for '{name}'. Unscheduled.");
            }
            Err(e) => {
                tracing::debug!(
                    "OTA update of '{name}' failed ({e:#}). Retry scheduled for next request."
                );
                self.publish_update(ieee, UpdateState::Scheduled, None, None);
            }
        }
    }

    /// herdsman `unscheduleOta`; an image uploaded for the schedule (a file in `<data>/ota`) is
    /// deleted. Stricter than zigbee2mqtt on purpose: it deletes any path that begins with
    /// `<data>/ota`, so `<data>/ota/../database.db` too.
    pub(super) async fn unschedule(&self, ieee: Ieee) {
        let scheduled = self
            .cx
            .update_device(ieee, Change::Volatile, |d| d.scheduled_ota.take())
            .flatten();
        if let Some(source) = scheduled {
            let uploaded = source
                .url
                .as_deref()
                .filter(|url| Path::new(url).parent() == Some(&self.data_dir.join("ota")));
            if let Some(path) = uploaded {
                let _ = tokio::fs::remove_file(path).await;
            }
            tracing::info!("Previously scheduled OTA update for '{ieee}' was cancelled");
        }
        self.publish_update(ieee, UpdateState::Idle, None, None);
    }

    /// Where the image of an update comes from: an uploaded image (saved below `<data>/ota`), an
    /// index / image file, or the zigbee-OTA index (`None`).
    async fn update_source(
        &self,
        ieee: Ieee,
        image: ImageSource,
        supports_ota: bool,
    ) -> Result<Option<String>, OtaError> {
        match image {
            ImageSource::Upload { data, file_name } => {
                let data = data.ok_or(OtaError::InvalidPayload)?;
                Ok(Some(
                    self.save_upload(ieee, &data, file_name.as_deref()).await?,
                ))
            }
            ImageSource::Url(url) => Ok(Some(url)),
            ImageSource::Index if !supports_ota => Err(OtaError::NotSupported),
            ImageSource::Index => Ok(None),
        }
    }

    /// Saves an uploaded image (hex `data`) below `<data>/ota`; the path.
    async fn save_upload(&self, ieee: Ieee, data: &str, file_name: Option<&str>) -> Result<String> {
        let file_name = file_name.map_or_else(|| format!("{ieee}_{}", now_ms()), String::from);
        let dir = self.data_dir.join("ota");
        tokio::fs::create_dir_all(&dir).await?;
        let path = dir.join(
            Path::new(&file_name)
                .file_name()
                .ok_or_else(|| anyhow!("invalid file_name"))?,
        );
        let image = hex::decode(data).context("invalid hex data")?;
        FileWrite::new(path.clone(), image).write_async().await?;
        Ok(path.to_string_lossy().into_owned())
    }

    /// Transfer settings: the request's values over the `ota` settings.
    pub(super) fn data_settings(&self, transfer: &Transfer) -> DataSettings {
        let settings = self.cx.settings();
        let s = &settings.ota;
        let given = |v: Option<u64>| v.filter(|v| *v > 0);
        let ms = |v: Option<u64>, default: u64| Duration::from_millis(given(v).unwrap_or(default));
        DataSettings {
            request_timeout: ms(
                transfer.image_block_request_timeout,
                s.image_block_request_timeout,
            ),
            response_delay: ms(
                transfer.image_block_response_delay,
                s.image_block_response_delay,
            ),
            base_size: given(transfer.default_maximum_data_size)
                .map_or(s.default_maximum_data_size, |v| v.min(255) as u8),
        }
    }

    /// `#readSoftwareBuildIDAndDateCode`: `swBuildId` / `dateCode` (read from the device with
    /// `send_policy`, cached in the database).
    async fn read_build_id(&self, ieee: Ieee, send_policy: Option<SendPolicy>) -> Json {
        let read = Action::WithOptions {
            options: ZclOptions {
                send_policy,
                ..ZclOptions::default()
            },
            action: Box::new(ZclAction::read("genBasic", ["dateCode", "swBuildId"])),
        };
        if self.cx.execute(ieee, &read).await.is_err() {
            return json!({});
        }
        // zigbee2mqtt `otaUpdate` saves the new build ID
        self.cx
            .update_device(ieee, Change::Structural, |d| {
                let get = |a: &str| {
                    d.endpoints
                        .values()
                        .find_map(|e| e.cached_attribute("genBasic", a))
                        .and_then(Json::as_str)
                        .map(String::from)
                };
                let (sw, date) = (get("swBuildId"), get("dateCode"));
                if sw.is_some() {
                    d.sw_build_id.clone_from(&sw);
                }
                if date.is_some() {
                    d.date_code.clone_from(&date);
                }
                json!({"software_build_id": sw, "date_code": date})
            })
            .unwrap_or_else(|| json!({}))
    }
}
