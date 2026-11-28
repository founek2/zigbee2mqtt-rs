//! `bridge/request/device/ota_update/{check,update}[/downgrade|/abort]` (zigbee2mqtt `otaUpdate`).

use std::path::Path;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value as Json, json};

use super::{DataSettings, Ota, Source, UpdateState};
use crate::devices::{Action, ZclAction};
use crate::services::DeviceIo;
use crate::util::now_ms;

/// A request payload field that is set (not `null`).
fn field<'a>(payload: &'a Json, key: &str) -> Option<&'a Json> {
    payload.get(key).filter(|v| !v.is_null())
}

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
        ieee: &str,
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
                self.abort
                    .lock()
                    .expect("poisoned")
                    .insert(ieee.to_string());
                self.publish_update(ieee, UpdateState::Available, None, None);
                return Ok(json!({"id": id}));
            }
            return Err(busy_error(&device_name));
        }
        match kind {
            "check" => {
                let source = Source {
                    url: field(payload, "url")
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
                    url: self.update_source(ieee, payload, supports_ota, &device_name)?,
                    downgrade,
                };
                self.handle_update(ieee, id, &device_name, &source, self.data_settings(payload))
                    .await
            }
            "schedule" | "unschedule" => {
                bail!("Scheduled OTA updates are not supported, use 'device/ota_update/update'")
            }
            other => bail!("Unknown OTA request '{other}'"),
        }
    }

    async fn handle_check(
        &self,
        ieee: &str,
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
        self.last_checked
            .lock()
            .expect("poisoned")
            .insert(ieee.to_string(), now_ms());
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
        ieee: &str,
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
        match self.update(ieee, source, settings, &mut rx).await {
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

    /// Where the image of an update comes from: an uploaded image (`hex`, saved below
    /// `<data>/ota`), an index / image `url`, or the zigbee-OTA index (`None`).
    fn update_source(
        &self,
        ieee: &str,
        payload: &Json,
        supports_ota: bool,
        device_name: &str,
    ) -> Result<Option<String>> {
        if let Some(hex) = field(payload, "hex") {
            let data = hex
                .get("data")
                .and_then(Json::as_str)
                .ok_or_else(|| anyhow!("Invalid payload"))?;
            let file_name = hex
                .get("file_name")
                .and_then(Json::as_str)
                .map_or_else(|| format!("{ieee}_{}", now_ms()), String::from);
            let dir = self.data_dir.join("ota");
            std::fs::create_dir_all(&dir)?;
            let path = dir.join(
                Path::new(&file_name)
                    .file_name()
                    .ok_or_else(|| anyhow!("invalid file_name"))?,
            );
            std::fs::write(&path, hex::decode(data).context("invalid hex data")?)?;
            return Ok(Some(path.to_string_lossy().into_owned()));
        }
        if let Some(url) = field(payload, "url").and_then(Json::as_str) {
            return Ok(Some(url.into()));
        }
        if !supports_ota {
            bail!("Device '{device_name}' does not support OTA updates");
        }
        Ok(None)
    }

    /// Transfer settings: the request's values over the `ota` settings.
    fn data_settings(&self, payload: &Json) -> DataSettings {
        let s = &self.settings;
        let ms = |k: &str, default: u64| {
            Duration::from_millis(
                field(payload, k)
                    .and_then(Json::as_u64)
                    .filter(|v| *v > 0)
                    .unwrap_or(default),
            )
        };
        DataSettings {
            request_timeout: ms("image_block_request_timeout", s.image_block_request_timeout),
            response_delay: ms("image_block_response_delay", s.image_block_response_delay),
            base_size: field(payload, "default_maximum_data_size")
                .and_then(Json::as_u64)
                .filter(|v| *v > 0)
                .map_or(s.default_maximum_data_size, |v| v.min(255) as u8),
        }
    }

    /// `swBuildId` / `dateCode` (read from the device, cached in the database).
    async fn read_build_id(&self, ieee: &str) -> Json {
        let read = Action::Zcl(ZclAction::Read {
            endpoint: None,
            cluster: "genBasic".into(),
            attributes: vec!["dateCode".into(), "swBuildId".into()],
            manufacturer_code: None,
        });
        if self.io.execute(ieee, &read).await.is_err() {
            return json!({});
        }
        self.io
            .update_device(ieee, |d| {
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
