//! A definition's meta flags, the events it reacts to and its polls.

use anyhow::Result;

use super::{Payload, ScriptFn};
use crate::action::Action;

/// herdsman definition `meta` read by converters other than the extend's own: the scene
/// converters (`scene_add`) read `supportsEnhancedHue` and `coverInverted`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DefinitionFlags {
    /// `meta.supportsEnhancedHue`
    pub supports_enhanced_hue: bool,
    /// `meta.coverInverted`
    pub cover_inverted: bool,
    /// `meta.omitOptionalLevelAndColorParams`: level / color commands without herdsman's
    /// `optionalParams` (`optionsMask`, `optionsOverride`)
    pub omit_optional_level_and_color_params: bool,
    /// `meta.publishDuplicateTransaction`: converters never drop a repeated transaction number
    pub publish_duplicate_transaction: bool,
    /// `meta.disableActionGroup`: command converters publish no `action_group`
    pub disable_action_group: bool,
    /// `meta.disableDefaultResponse`: cluster commands of `/set` are sent with the frame's
    /// disable default response bit, without waiting for one (herdsman `utils.getOptions`).
    pub disable_default_response: bool,
    /// `meta.pinCodeCount`: the number of pincode users of a lock (`tz.pincode_lock`, ..)
    pub pin_code_count: Option<u16>,
    /// `meta.timeout` in milliseconds: how long the requests of a `/set` / `/get` wait for
    /// their response (herdsman `utils.getOptions`)
    pub timeout_ms: Option<u32>,
    /// `meta.separateWhite`: `tuya_light_wz5` keeps the white channel's brightness apart
    /// (`white_brightness`)
    pub separate_white: bool,
    /// `meta.tuyaColorTempInMireds`: `tuya.tz.led_control` sends the color temperature in
    /// mireds instead of mapping 500..154 to 0..254
    pub tuya_color_temp_in_mireds: bool,
}

/// A [`DefinitionFlags`] flag that a definition sets for the devices matching a condition
/// (herdsman meta given as a function of the entity, `(entity) => ..`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefinitionFlag {
    SupportsEnhancedHue,
    DisableDefaultResponse,
}

impl DefinitionFlags {
    /// The flags of either (`Object.assign` of extend metas only ever sets them).
    #[must_use]
    pub fn or(self, other: Self) -> Self {
        Self {
            supports_enhanced_hue: self.supports_enhanced_hue || other.supports_enhanced_hue,
            cover_inverted: self.cover_inverted || other.cover_inverted,
            omit_optional_level_and_color_params: self.omit_optional_level_and_color_params
                || other.omit_optional_level_and_color_params,
            publish_duplicate_transaction: self.publish_duplicate_transaction
                || other.publish_duplicate_transaction,
            disable_action_group: self.disable_action_group || other.disable_action_group,
            disable_default_response: self.disable_default_response
                || other.disable_default_response,
            // the first extend's value wins (`{...ext.meta, ...meta}`)
            pin_code_count: self.pin_code_count.or(other.pin_code_count),
            timeout_ms: self.timeout_ms.or(other.timeout_ms),
            separate_white: self.separate_white || other.separate_white,
            tuya_color_temp_in_mireds: self.tuya_color_temp_in_mireds
                || other.tuya_color_temp_in_mireds,
        }
    }

    /// Sets `flag`.
    pub fn set(&mut self, flag: DefinitionFlag) {
        match flag {
            DefinitionFlag::SupportsEnhancedHue => self.supports_enhanced_hue = true,
            DefinitionFlag::DisableDefaultResponse => self.disable_default_response = true,
        }
    }
}

/// The zigbee2mqtt events a definition's `onEvent` sees and that may run actions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceEvent {
    /// `start`: zigbee2mqtt started (every device not disabled)
    Start,
    /// `deviceJoined`
    Joined,
    /// `deviceAnnounce`
    Announce,
    /// `deviceNetworkAddressChanged`: a known device announced itself with a new address
    NetworkAddressChanged,
    /// `deviceOptionsChanged`: the user changed the device's options
    OptionsChanged,
    /// `deviceInterview`: any interview status (started, successful, failed)
    Interview,
    /// `deviceInterview` with `status: "successful"` (`deviceInterview:successful`)
    InterviewSuccessful,
}

impl DeviceEvent {
    /// Whether a hook on `self` runs when `event` happens: a successful interview is also a
    /// `deviceInterview`.
    pub fn fires_on(self, event: DeviceEvent) -> bool {
        self == event || (self == Self::Interview && event == Self::InterviewSuccessful)
    }
}

impl DeviceEvent {
    /// The name of an `on_event` hook's `events`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Joined => "deviceJoined",
            Self::Announce => "deviceAnnounce",
            Self::NetworkAddressChanged => "deviceNetworkAddressChanged",
            Self::OptionsChanged => "deviceOptionsChanged",
            Self::Interview => "deviceInterview",
            Self::InterviewSuccessful => "deviceInterview:successful",
        }
    }
}

impl std::str::FromStr for DeviceEvent {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "start" => Self::Start,
            "deviceJoined" => Self::Joined,
            "deviceAnnounce" => Self::Announce,
            "deviceNetworkAddressChanged" => Self::NetworkAddressChanged,
            "deviceOptionsChanged" => Self::OptionsChanged,
            "deviceInterview" => Self::Interview,
            "deviceInterview:successful" => Self::InterviewSuccessful,
            _ => anyhow::bail!("unknown device event '{s}'"),
        })
    }
}

/// An `onEvent` handler: on any of `events`, `actions` run in order, then those `script`
/// (`|event, meta|`) returns. A failing step is logged and the next one runs, like herdsman's
/// `.catch`.
#[derive(Clone, Debug, Default)]
pub struct EventHook {
    pub events: Vec<DeviceEvent>,
    /// For [`DeviceEvent::OptionsChanged`]: only when one of these options has another value
    /// (handlers comparing `event.data.from` with `event.data.to`); empty: any change.
    pub options: Vec<String>,
    pub actions: Vec<Action>,
    pub script: Option<ScriptFn>,
}

impl EventHook {
    /// A `deviceAnnounce` handler.
    pub fn on_announce(actions: Vec<Action>) -> Self {
        Self {
            events: vec![DeviceEvent::Announce],
            actions,
            ..Default::default()
        }
    }

    /// Whether the hook runs when the options named `changed` got another value.
    pub fn watches(&self, changed: &[String]) -> bool {
        self.options.is_empty() || self.options.iter().any(|o| changed.contains(o))
    }
}

/// `deviceOptionsChanged`'s `event.data`: the device's options before and after the change.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OptionsChange {
    pub from: Payload,
    pub to: Payload,
}

impl OptionsChange {
    /// The names of the options whose value changed (added, removed or another value), sorted.
    pub fn changed(&self) -> Vec<String> {
        let mut keys: Vec<String> = (self.from.keys().chain(self.to.keys()))
            .filter(|key| self.from.get(*key) != self.to.get(*key))
            .cloned()
            .collect();
        keys.sort_unstable();
        keys.dedup();
        keys
    }

    /// `event.data` as a hook's script reads it: `#{ from, to }`.
    pub fn data(&self) -> serde_json::Value {
        serde_json::json!({ "from": self.from, "to": self.to })
    }
}

#[cfg(test)]
mod options_change_tests {
    use super::OptionsChange;
    use serde_json::json;

    #[test]
    fn changed_names_added_removed_and_changed_options() {
        let obj = |v: serde_json::Value| v.as_object().cloned().unwrap_or_default();
        let change = OptionsChange {
            from: obj(json!({"a": 1, "b": 2, "c": 3})),
            to: obj(json!({"b": 2, "c": 4, "d": 5})),
        };
        assert_eq!(change.changed(), ["a", "c", "d"]);
        assert!(OptionsChange::default().changed().is_empty());
    }
}

/// herdsman `device.customReadResponse`: how a device's read requests are answered instead of with
/// the defaults.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CustomReadResponse {
    /// `m.customTimeResponse("1970_UTC")`: Unix time, and the local time
    Unix,
    /// `m.customTimeResponse("2000_LOCAL")`: local seconds since 2000
    Local2000,
    /// SONOFF `swvznGenTimeCompatResponse`: the coordinator's time, zone, local time and DST
    /// shift, with DST start and end 0
    ZeroDst,
    /// Bosch `handleZclVersionReadRequest`: a genBasic read that asks for `zclVersion` gets
    /// `zclVersion` 1 alone
    ZclVersion,
    /// IKEA `handleAppVersionReadRequest`: a genBasic read that asks for `appVersion` gets
    /// `appVersion` 99 alone
    AppVersion,
    /// A cluster's attributes as they are cached for the endpoint that asks (Schneider
    /// Electric's thermostats, which read their setpoint from the coordinator)
    Cached(&'static CachedReads),
    /// Fixed answers to the reads of one cluster on one endpoint of the device, on a profile of
    /// their own (the Control4 SR260's controller identity)
    Fixed(&'static FixedReads),
    /// `customReadResponse` returning `true` for the reads of this cluster: they get no answer
    /// (Woolley's plugs, which keep asking for `genTime`)
    Ignore(u16),
}

/// [`CustomReadResponse::Cached`]: answers a read of `cluster` when every attribute asked for is
/// listed and has a number cached (or an `otherwise`); any other read gets the default answer.
#[derive(Debug, PartialEq, Eq)]
pub struct CachedReads {
    pub cluster: u16,
    /// The name the cluster's attributes are cached under
    pub cluster_name: &'static str,
    pub attributes: &'static [CachedRead],
    /// The coordinator endpoint that answers
    pub src_endpoint: u8,
}

/// [`CustomReadResponse::Fixed`]: answers every read of `cluster` on the device's `endpoint`,
/// the attributes listed with their value, any other unsupported. As herdsman's `readResponse`
/// of a JavaScript object, the records come by ascending attribute ID, once each.
#[derive(Debug, PartialEq, Eq)]
pub struct FixedReads {
    pub cluster: u16,
    pub endpoint: u8,
    pub profile: u16,
    /// The coordinator endpoint that answers
    pub src_endpoint: u8,
    pub attributes: &'static [FixedRead],
}

/// An attribute of [`FixedReads`].
#[derive(Debug, PartialEq, Eq)]
pub struct FixedRead {
    pub id: u16,
    pub data_type: u8,
    pub value: FixedValue,
}

/// The value of a [`FixedRead`].
#[derive(Debug, PartialEq, Eq)]
pub enum FixedValue {
    Number(u64),
    /// The value of a key of the device's `meta` (unsupported while it has none)
    DeviceMeta(&'static str),
}

/// An attribute of [`CachedReads`].
#[derive(Debug, PartialEq, Eq)]
pub struct CachedRead {
    pub id: u16,
    pub name: &'static str,
    pub data_type: u8,
    /// The answer while nothing is cached
    pub otherwise: Option<u8>,
}

/// herdsman `m.poll()`: actions executed periodically.
#[derive(Clone, Debug)]
pub struct Poll {
    /// Default interval; `<= 0` disables the poll.
    pub interval_secs: i64,
    /// Device option overriding the interval (e.g. `measurement_poll_interval`).
    pub option: Option<String>,
    pub actions: Vec<Action>,
}

/// herdsman-converters `MAX_POLL_INTERVAL_SECONDS` (20 days)
const MAX_POLL_INTERVAL_SECONDS: f64 = 20.0 * 24.0 * 60.0 * 60.0;

impl Poll {
    /// Interval in seconds for a device with `options`, `None` when polling is disabled; an
    /// option that isn't a number, or beyond 20 days, is herdsman's error (no poll then).
    #[expect(
        clippy::cast_possible_truncation,
        reason = "poll intervals are whole seconds"
    )]
    pub fn interval(&self, options: &Payload) -> Result<Option<u64>> {
        #[expect(clippy::cast_precision_loss, reason = "a default interval in seconds")]
        let default = self.interval_secs as f64;
        let secs = match self.option.as_deref() {
            Some(o) => match options.get(o).filter(|v| !v.is_null()) {
                Some(v) => crate::utils::to_number(v, Some(o))?,
                None => default,
            },
            None => default,
        };
        if !secs.is_finite() || secs > MAX_POLL_INTERVAL_SECONDS {
            let name = self.option.as_deref().unwrap_or("undefined");
            anyhow::bail!(
                "{name} must be finite and no greater than {MAX_POLL_INTERVAL_SECONDS} seconds"
            );
        }
        Ok(u64::try_from(secs as i64).ok().filter(|s| *s > 0))
    }
}
