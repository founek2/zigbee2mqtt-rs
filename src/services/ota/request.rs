//! `bridge/request/device/ota_update/{check,update,schedule,unschedule}[/downgrade|/abort]`
//! (zigbee2mqtt `otaUpdate`).

use std::path::Path;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value as Json, json};

use super::{DataSettings, Ota, Source, UpdateState, ota_endpoint};
use crate::database::Change;
use crate::devices::{Action, Fields, ZclAction};
use crate::services::DeviceIo;
use crate::types::Ieee;
use crate::util::{FileWrite, now_ms};

fn merge(a: &mut Json, b: Json) {
    if let (Json::Object(a), Json::Object(b)) = (a, b) {
        a.extend(b);
    }
}

fn busy_error(device_name: &str) -> anyhow::Error {
    anyhow!("OTA update or check for update already in progress for '{device_name}'")
}

impl<C: DeviceIo> Ota<C> {
    /// Handles the request `name` for the device `ieee` (`id` as given in the request).
    pub async fn handle_request(
        &self,
        name: &str,
        ieee: Ieee,
        id: &str,
        payload: &Json,
    ) -> Result<Json> {
        let mut parts = name.trim_start_matches("device/ota_update/").split('/');
        let kind = parts.next().unwrap_or_default();
        let modifier = parts.next();
        let (downgrade, abort) = (modifier == Some("downgrade"), modifier == Some("abort"));
        let dev = self
            .io
            .device(ieee)
            .ok_or_else(|| anyhow!("Device '{id}' does not exist"))?;
        let device_name = self.io.friendly_name(ieee);
        let supports_ota = self
            .io
            .definition_for(&dev)
            .is_some_and(|d| d.ota.is_some());

        if self.in_progress(ieee) {
            if kind == "update" && abort {
                self.abort.lock().insert(ieee);
                self.publish_update(ieee, UpdateState::Available, None, None);
                return Ok(json!({"id": id}));
            }
            return Err(busy_error(&device_name));
        }
        match kind {
            "check" => {
                let source = Source {
                    url: payload
                        .defined("url")
                        .and_then(Json::as_str)
                        .map(String::from),
                    downgrade,
                };
                if source.url.is_none() && !supports_ota {
                    bail!("Device '{device_name}' does not support OTA updates");
                }
                self.handle_check(ieee, id, &device_name, &source).await
            }
            "update" if abort => bail!("No OTA in progress to abort for device '{device_name}'"),
            "update" => {
                let source = Source {
                    url: self
                        .update_source(ieee, payload, supports_ota, &device_name)
                        .await?,
                    downgrade,
                };
                self.handle_update(ieee, id, &device_name, &source, self.data_settings(payload))
                    .await
            }
            "schedule" => {
                let source = Source {
                    url: self
                        .update_source(ieee, payload, supports_ota, &device_name)
                        .await?,
                    downgrade,
                };
                self.schedule(ieee, source)?;
                let mut response = json!({"id": id});
                if let Some(url) = self.io.device(ieee).and_then(|d| d.scheduled_ota?.url) {
                    response["url"] = json!(url);
                }
                Ok(response)
            }
            "unschedule" => {
                self.unschedule(ieee).await;
                Ok(json!({"id": id}))
            }
            other => bail!("Unknown OTA request '{other}'"),
        }
    }

    async fn handle_check(
        &self,
        ieee: Ieee,
        id: &str,
        device_name: &str,
        source: &Source,
    ) -> Result<Json> {
        let (_busy, mut rx) = self.busy(ieee).ok_or_else(|| busy_error(device_name))?;
        tracing::info!("Checking if OTA update available for '{device_name}'");
        let result = self.check(ieee, source, &mut rx).await.map_err(|e| {
            anyhow!("Failed to check if OTA update available for '{device_name}' ({e:#})")
        })?;
        tracing::info!(
            "{}OTA update available for '{device_name}'",
            if result.available { "" } else { "No " }
        );
        self.publish_update(ieee, UpdateState::Checked(&result), None, None);
        self.last_checked.lock().insert(ieee, now_ms());
        Ok(json!({
            "id": id,
            "update_available": result.available,
            "downgrade": source.downgrade,
            "source": result.meta.as_ref().map(|m| m.url.clone()),
            "release_notes": result.meta.as_ref().and_then(|m| m.release_notes.clone()),
        }))
    }

    async fn handle_update(
        &self,
        ieee: Ieee,
        id: &str,
        device_name: &str,
        source: &Source,
        settings: DataSettings,
    ) -> Result<Json> {
        let (_busy, mut rx) = self.busy(ieee).ok_or_else(|| busy_error(device_name))?;
        tracing::info!(
            "OTA updating '{device_name}' to {} firmware",
            if source.downgrade {
                "previous"
            } else {
                "latest"
            }
        );
        let from_build = self.read_build_id(ieee).await;
        match self.update(ieee, source, settings, &mut rx, None).await {
            Ok((from, Some(to))) => {
                tracing::info!("Finished update of '{device_name}'");
                let mut from_json = json!({"file_version": from});
                let mut to_json = json!({"file_version": to});
                merge(&mut from_json, from_build);
                merge(&mut to_json, self.read_build_id(ieee).await);
                Ok(json!({"id": id, "from": from_json, "to": to_json}))
            }
            Ok((_, None)) => {
                bail!("Update of '{device_name}' failed (No image currently available)")
            }
            Err(e) => {
                self.publish_update(ieee, UpdateState::Available, None, None);
                tracing::debug!("OTA update of '{device_name}' failed ({e:#})");
                bail!("OTA update of '{device_name}' failed ({e:#})")
            }
        }
    }

    /// herdsman `scheduleOta`: the update runs on the device's next Query Next Image Request.
    fn schedule(&self, ieee: Ieee, source: Source) -> Result<()> {
        ota_endpoint(&self.device(ieee)?)?;
        // herdsman `scheduleOta` doesn't `save()`
        let replaced = self.io.update_device(ieee, Change::Volatile, |d| {
            d.scheduled_ota.replace(source).is_some()
        });
        if replaced == Some(true) {
            tracing::info!(
                "Previously scheduled OTA update for '{ieee}' was cancelled in favor of new schedule request"
            );
        }
        tracing::info!("Scheduled OTA update for '{ieee}' on next request from device");
        self.publish_update(ieee, UpdateState::Scheduled, None, None);
        Ok(())
    }

    /// herdsman `unscheduleOta`; an image uploaded for the schedule (below `<data>/ota`) is
    /// deleted.
    async fn unschedule(&self, ieee: Ieee) {
        let scheduled = self
            .io
            .update_device(ieee, Change::Volatile, |d| d.scheduled_ota.take())
            .flatten();
        if let Some(source) = scheduled {
            let uploaded = source
                .url
                .as_deref()
                .filter(|url| Path::new(url).starts_with(self.data_dir.join("ota")));
            if let Some(path) = uploaded {
                let _ = tokio::fs::remove_file(path).await;
            }
            tracing::info!("Previously scheduled OTA update for '{ieee}' was cancelled");
        }
        self.publish_update(ieee, UpdateState::Idle, None, None);
    }

    /// Where the image of an update comes from: an uploaded image (`hex`, saved below
    /// `<data>/ota`), an index / image `url`, or the zigbee-OTA index (`None`).
    async fn update_source(
        &self,
        ieee: Ieee,
        payload: &Json,
        supports_ota: bool,
        device_name: &str,
    ) -> Result<Option<String>> {
        if let Some(hex) = payload.defined("hex") {
            let data = hex
                .get_str("data")
                .ok_or_else(|| anyhow!("Invalid payload"))?;
            let file_name = hex
                .get_str("file_name")
                .map_or_else(|| format!("{ieee}_{}", now_ms()), String::from);
            let dir = self.data_dir.join("ota");
            tokio::fs::create_dir_all(&dir).await?;
            let path = dir.join(
                Path::new(&file_name)
                    .file_name()
                    .ok_or_else(|| anyhow!("invalid file_name"))?,
            );
            let image = hex::decode(data).context("invalid hex data")?;
            FileWrite::new(path.clone(), image).write_async().await?;
            return Ok(Some(path.to_string_lossy().into_owned()));
        }
        if let Some(url) = payload.defined("url").and_then(Json::as_str) {
            return Ok(Some(url.into()));
        }
        if !supports_ota {
            bail!("Device '{device_name}' does not support OTA updates");
        }
        Ok(None)
    }

    /// Transfer settings: the request's values over the `ota` settings.
    pub(super) fn data_settings(&self, payload: &Json) -> DataSettings {
        let s = &self.settings;
        let ms = |k: &str, default: u64| {
            Duration::from_millis(
                payload
                    .defined(k)
                    .and_then(Json::as_u64)
                    .filter(|v| *v > 0)
                    .unwrap_or(default),
            )
        };
        DataSettings {
            request_timeout: ms("image_block_request_timeout", s.image_block_request_timeout),
            response_delay: ms("image_block_response_delay", s.image_block_response_delay),
            base_size: payload
                .defined("default_maximum_data_size")
                .and_then(Json::as_u64)
                .filter(|v| *v > 0)
                .map_or(s.default_maximum_data_size, |v| v.min(255) as u8),
        }
    }

    /// `swBuildId` / `dateCode` (read from the device, cached in the database).
    async fn read_build_id(&self, ieee: Ieee) -> Json {
        let read = Action::Zcl(ZclAction::read("genBasic", ["dateCode", "swBuildId"]));
        if self.io.execute(ieee, &read).await.is_err() {
            return json!({});
        }
        // zigbee2mqtt `otaUpdate` saves the new build ID
        self.io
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
