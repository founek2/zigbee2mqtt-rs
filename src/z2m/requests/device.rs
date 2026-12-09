//! `bridge/request/device/*`: rename, remove, options, interview, configure, OTA updates,
//! external definitions; bindings and reporting are in `bind.rs` / `reporting.rs`.

use serde::Deserialize;
use serde_json::{Map, Value as Json, json};

use super::payload::{Loose, lenient, parse, parse_or};
use super::{Result, unsupported};
use crate::app::RemoveDevice;
use crate::core::ConfigureTrigger;
use crate::z2m::Bridge;
use crate::z2m::error::ApiError;

/// Requests naming just a device: `{id}` (or the ID alone, where zigbee2mqtt allows it).
#[derive(Deserialize)]
struct Id {
    id: Loose<String>,
}

#[derive(Deserialize)]
struct Rename {
    from: Option<String>,
    to: String,
    #[serde(default, deserialize_with = "lenient")]
    last: bool,
    #[serde(default, deserialize_with = "lenient")]
    homeassistant_rename: bool,
}

#[derive(Deserialize)]
struct Remove {
    id: Loose<String>,
    #[serde(default, deserialize_with = "lenient")]
    force: bool,
    #[serde(default, deserialize_with = "lenient")]
    block: bool,
    #[serde(default, deserialize_with = "lenient")]
    keep_config: bool,
    #[serde(default, deserialize_with = "lenient")]
    clear_cache: bool,
}

#[derive(Deserialize)]
struct Options {
    id: String,
    options: Map<String, Json>,
}

impl Bridge {
    pub(super) async fn device_request(&self, name: &str, p: &Json) -> Result<Json> {
        let c = &self.app;
        match name {
            "device/bind" => self.bind_request(p, false).await,
            "device/unbind" => self.bind_request(p, true).await,
            "device/binds/clear" => self.clear_binds_request(p).await,
            // `device/configure_reporting`: zigbee2mqtt's older name
            "device/reporting/configure" | "device/configure_reporting" => {
                self.configure_reporting_request(p).await
            }
            "device/reporting/read" => self.read_reporting_request(p).await,
            "device/rename" => {
                let r: Rename = parse(p)?;
                let to = r.to.trim();
                let ieee = if r.last {
                    c.zigbee().last_joined().ok_or(ApiError::NoneJoined)?
                } else {
                    self.device_by_name(&r.from.ok_or(ApiError::InvalidPayload)?)?
                };
                let old = c.rename_device(ieee, to, r.homeassistant_rename)?;
                Ok(json!({"from": old, "to": to, "homeassistant_rename": r.homeassistant_rename}))
            }
            "device/remove" => {
                let r: Remove = parse_or(p, "id")?;
                let id = r.id.as_str().trim();
                let ieee = self.device_by_name(id)?;
                let name = c.friendly_name(ieee);
                let flags = format!(
                    " (block: {}, force: {}, keep config: {}, clear cache: {})",
                    r.block, r.force, r.keep_config, r.clear_cache
                );
                tracing::info!("Removing device '{name}'{flags}");
                let how = RemoveDevice {
                    force: r.force,
                    block: r.block,
                    keep_config: r.keep_config,
                };
                if let Err(error) = c.remove_device(ieee, how).await {
                    return Err(ApiError::RemoveFailed { name, flags, error });
                }
                tracing::info!("Successfully removed device '{name}'{flags}");
                Ok(json!({"id": id, "block": r.block, "force": r.force,
                          "keep_config": r.keep_config, "clear_cache": r.clear_cache}))
            }
            n if n.starts_with("device/ota_update/") => {
                let Id { id } = parse_or(p, "id")?;
                let id = id.as_str().trim();
                let ieee = self.device_by_name(id)?;
                self.ota
                    .handle_request(n, ieee, id, p)
                    .await
                    .map_err(|e| ApiError::ota(e, id, c.friendly_name(ieee)))
            }
            "device/options" => {
                let r: Options = parse(p)?;
                let ieee = self.device_by_name(&r.id)?;
                let change = c.set_device_options(ieee, &r.options)?;
                Ok(self.entity_options_response("device", &r.id, change))
            }
            "device/generate_external_definition" => {
                // zigbee2mqtt: an object with `id`; the source is a zigbee2mqtt-rs device script
                let Id { id } = parse(p)?;
                let dev = self.device_record(id.as_str())?;
                let source = crate::devices::generate::generate_source(&dev);
                Ok(json!({"id": id.0, "source": source}))
            }
            "device/interview" => {
                let Id { id } = parse(p)?;
                let ieee = self.device_by_name(id.as_str())?;
                c.zigbee().interview(ieee).await;
                if c.zigbee().device(ieee).is_none_or(|d| !d.is_interviewed()) {
                    return Err(ApiError::InterviewFailed(id.0));
                }
                Ok(json!({"id": id.0}))
            }
            "device/configure" => {
                let Id { id } = parse_or(p, "id")?;
                let id = id.as_str().trim();
                let dev = self.device_record(id)?;
                if c.zigbee()
                    .definition_for(&dev)
                    .is_none_or(|d| d.configure.is_empty())
                {
                    return Err(ApiError::CannotConfigure(c.display_name(&dev)));
                }
                c.zigbee()
                    .configure(dev.ieee_addr, ConfigureTrigger::Request)
                    .await
                    .map_err(ApiError::ConfigureFailed)?;
                Ok(json!({"id": id}))
            }
            other => Err(unsupported(other)),
        }
    }
}
