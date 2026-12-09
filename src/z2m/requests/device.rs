//! `bridge/request/device/*`: rename, remove, options, interview, configure, OTA updates,
//! external definitions; bindings and reporting are in `bind.rs` / `reporting.rs`.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value as Json};

use super::bind::{BindRequest, ClearBinds, Unbind};
use super::payload::{Loose, lenient};
use super::reporting::{Configure, Read};
use super::router::{Request, Routes, route};
use super::{EntityOptionsResponse, IdResponse, Renamed, Result};
use crate::app::RemoveDevice;
use crate::core::ConfigureTrigger;
use crate::z2m::Bridge;
use crate::z2m::error::ApiError;

/// `bridge/request/device/*` (zigbee2mqtt's bridge and bind extensions; OTA updates are
/// routed by their own prefix, see `ota.rs`).
pub(super) const DEVICE_REQUESTS: Routes = &[
    ("device/bind", route::<BindRequest>),
    ("device/unbind", route::<Unbind>),
    ("device/binds/clear", route::<ClearBinds>),
    ("device/reporting/configure", route::<Configure>),
    // zigbee2mqtt's older name
    ("device/configure_reporting", route::<Configure>),
    ("device/reporting/read", route::<Read>),
    ("device/rename", route::<Rename>),
    ("device/remove", route::<Remove>),
    ("device/options", route::<Options>),
    (
        "device/generate_external_definition",
        route::<GenerateExternalDefinition>,
    ),
    ("device/interview", route::<Interview>),
    ("device/configure", route::<ConfigureDevice>),
];

/// Requests naming just a device: `{id}` (or the ID alone, where zigbee2mqtt allows it).
#[derive(Deserialize)]
pub(super) struct Id {
    pub(super) id: Loose<String>,
}

/// zigbee2mqtt: an object with `id`; the source is a zigbee2mqtt-rs device script.
#[derive(Deserialize)]
#[serde(transparent)]
struct GenerateExternalDefinition(Id);

#[derive(Deserialize)]
#[serde(transparent)]
struct Interview(Id);

#[derive(Deserialize)]
#[serde(transparent)]
struct ConfigureDevice(Id);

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

#[derive(Serialize)]
struct Removed {
    id: String,
    block: bool,
    force: bool,
    keep_config: bool,
    clear_cache: bool,
}

#[derive(Serialize)]
struct ExternalDefinition {
    id: String,
    /// the device script
    source: String,
}

impl Request for Rename {
    type Response = Renamed;

    async fn handle(self, b: &Bridge) -> Result<Renamed> {
        let c = &b.app;
        let to = self.to.trim();
        let ieee = if self.last {
            c.zigbee().last_joined().ok_or(ApiError::NoneJoined)?
        } else {
            b.device_by_name(&self.from.ok_or(ApiError::InvalidPayload)?)?
        };
        let from = c.rename_device(ieee, to, self.homeassistant_rename)?;
        Ok(Renamed {
            from,
            to: to.into(),
            homeassistant_rename: self.homeassistant_rename,
        })
    }
}

impl Request for Remove {
    const BARE: Option<&'static str> = Some("id");
    type Response = Removed;

    async fn handle(self, b: &Bridge) -> Result<Removed> {
        let (c, r) = (&b.app, self);
        let id = r.id.as_str().trim();
        let ieee = b.device_by_name(id)?;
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
        Ok(Removed {
            id: id.into(),
            block: r.block,
            force: r.force,
            keep_config: r.keep_config,
            clear_cache: r.clear_cache,
        })
    }
}

impl Request for Options {
    type Response = EntityOptionsResponse;

    async fn handle(self, b: &Bridge) -> Result<EntityOptionsResponse> {
        let ieee = b.device_by_name(&self.id)?;
        let change = b.app.set_device_options(ieee, &self.options)?;
        Ok(b.entity_options_response("device", &self.id, change))
    }
}

impl Request for GenerateExternalDefinition {
    type Response = ExternalDefinition;

    async fn handle(self, b: &Bridge) -> Result<ExternalDefinition> {
        let Id { id } = self.0;
        let dev = b.device_record(id.as_str())?;
        let source = crate::devices::generate::generate_source(&dev);
        Ok(ExternalDefinition { id: id.0, source })
    }
}

impl Request for Interview {
    type Response = IdResponse;

    async fn handle(self, b: &Bridge) -> Result<IdResponse> {
        let Id { id } = self.0;
        let c = &b.app;
        let ieee = b.device_by_name(id.as_str())?;
        c.zigbee().interview(ieee).await;
        if c.zigbee().device(ieee).is_none_or(|d| !d.is_interviewed()) {
            return Err(ApiError::InterviewFailed(id.0));
        }
        Ok(IdResponse { id: id.0 })
    }
}

impl Request for ConfigureDevice {
    const BARE: Option<&'static str> = Some("id");
    type Response = IdResponse;

    async fn handle(self, b: &Bridge) -> Result<IdResponse> {
        let c = &b.app;
        let id = self.0.id.as_str().trim();
        let dev = b.device_record(id)?;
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
        Ok(IdResponse { id: id.into() })
    }
}
