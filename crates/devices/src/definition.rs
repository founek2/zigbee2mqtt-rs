//! A device definition: model, fingerprints, converters, exposes, configure.

use std::borrow::Cow;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::{Value as Json, json};

use crate::Extend;
use crate::action::Action;
use crate::exposes::{self, Expose};
use crate::{
    DynamicExposes, EndpointNames, FromZigbee, Payload, Poll, Responder, ToZigbee, ZclMessage,
};
use model::database::DeviceRecord;
use protocol::types::{DeviceType, Ieee};
use protocol::zcl::CustomCluster;

/// Text of a fingerprint: borrowed from the bundled index (`build.rs` writes it as static data),
/// owned when read from an evaluated script.
pub type Text = Cow<'static, str>;

/// herdsman-converters `Fingerprint` (the fields used by the supported devices).
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct Fingerprint {
    pub model_id: Option<Text>,
    pub manufacturer_name: Option<Text>,
    /// `type`: `EndDevice`, `Router`
    pub device_type: Option<DeviceType>,
    /// `applicationVersion`
    pub application_version: Option<u64>,
    /// `softwareBuildID`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub software_build_id: Option<Text>,
    /// `manufacturerID`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manufacturer_id: Option<u16>,
    /// `dateCode`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date_code: Option<Text>,
    /// `hardwareVersion`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hardware_version: Option<u64>,
    /// `stackVersion`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stack_version: Option<u64>,
    /// `zclVersion`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zcl_version: Option<u64>,
    /// `powerSource` (`"Mains (single phase)"`, `"Battery"`, ...)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub power_source: Option<Text>,
    /// `ieeeAddr`: Green Power devices are told apart by their source ID
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ieee_addr: Option<IeeePattern>,
    pub endpoints: Option<Cow<'static, [FingerprintEndpoint]>>,
    pub priority: i64,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct FingerprintEndpoint {
    pub id: Option<u8>,
    pub profile_id: Option<u16>,
    pub device_id: Option<u16>,
    pub input_clusters: Option<Cow<'static, [u16]>>,
    pub output_clusters: Option<Cow<'static, [u16]>>,
}

impl Fingerprint {
    /// A fingerprint without fields (`..Fingerprint::EMPTY` in the bundled index, where
    /// `Default` can't be called).
    pub const EMPTY: Self = Self {
        model_id: None,
        manufacturer_name: None,
        device_type: None,
        application_version: None,
        software_build_id: None,
        manufacturer_id: None,
        date_code: None,
        hardware_version: None,
        stack_version: None,
        zcl_version: None,
        power_source: None,
        ieee_addr: None,
        endpoints: None,
        priority: 0,
    };
}

impl FingerprintEndpoint {
    /// An endpoint without fields (`..FingerprintEndpoint::EMPTY` in the bundled index).
    pub const EMPTY: Self = Self {
        id: None,
        profile_id: None,
        device_id: None,
        input_clusters: None,
        output_clusters: None,
    };
}

impl Fingerprint {
    /// `isFingerprintMatch`
    pub fn matches(&self, dev: &DeviceRecord) -> bool {
        let eq = |f: &Option<Text>, d: &Option<String>| {
            f.as_deref().is_none_or(|f| d.as_deref() == Some(f))
        };
        let basic = eq(&self.model_id, &dev.model_id)
            && eq(&self.manufacturer_name, &dev.manuf_name)
            && self.device_type.is_none_or(|t| dev.device_type == t)
            && self
                .application_version
                .is_none_or(|v| dev.app_version == Some(v))
            && eq(&self.software_build_id, &dev.sw_build_id)
            && self.manufacturer_id.is_none_or(|v| dev.manuf_id == Some(v))
            // `!fingerprint.dateCode || ...`: an empty string matches anything
            && self.date_code.as_deref().is_none_or(|v| v.is_empty() || dev.date_code.as_deref() == Some(v))
            && self.hardware_version.is_none_or(|v| dev.hw_version == Some(v))
            && self.stack_version.is_none_or(|v| dev.stack_version == Some(v))
            && self.zcl_version.is_none_or(|v| dev.zcl_version == Some(v))
            && eq(&self.power_source, &dev.power_source)
            && (self.ieee_addr.as_ref()).is_none_or(|p| p.matches(dev.ieee_addr));
        let Some(endpoints) = &self.endpoints else {
            return basic;
        };
        if !basic
            || endpoints.iter().map(|e| e.id).collect::<Vec<_>>()
                != dev.ep_list.iter().map(|e| Some(*e)).collect::<Vec<_>>()
        {
            return false;
        }
        endpoints.iter().all(|f| {
            let d = f.id.and_then(|id| dev.endpoint(id));
            f.device_id
                .is_none_or(|v| d.is_some_and(|d| d.dev_id == Some(v)))
                && f.profile_id
                    .is_none_or(|v| d.is_some_and(|d| d.prof_id == Some(v)))
                && f.input_clusters
                    .as_ref()
                    .is_none_or(|v| d.is_some_and(|d| d.in_cluster_list[..] == v[..]))
                && f.output_clusters
                    .as_ref()
                    .is_none_or(|v| d.is_some_and(|d| d.out_cluster_list[..] == v[..]))
        })
    }
}

/// The `ieeeAddr` regular expression of a fingerprint. herdsman-converters' are all an
/// anchored address with `.` for any digit (`^0x00000000005.....$`), the only form accepted.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct IeeePattern(Text);

impl IeeePattern {
    /// Whether the address matches, written as herdsman does (`0x` and 16 lowercase digits).
    pub fn matches(&self, ieee: Ieee) -> bool {
        let address = ieee.to_string();
        let pattern = &self.0[1..self.0.len() - 1];
        pattern.len() == address.len()
            && (pattern.bytes().zip(address.bytes())).all(|(p, a)| p == b'.' || p == a)
    }

    /// A pattern of the bundled index (`build.rs` lowercases it); one that isn't accepted fails
    /// the build.
    pub const fn from_static(pattern: &'static str) -> Self {
        assert!(
            Self::is_simple(pattern.as_bytes()),
            "unsupported ieee_addr pattern (only ^0x...$ with . wildcards)"
        );
        Self(Cow::Borrowed(pattern))
    }

    /// `^0x...$` with hexadecimal digits and `.` wildcards.
    const fn is_simple(p: &[u8]) -> bool {
        let n = p.len();
        if n < 4 || p[0] != b'^' || p[n - 1] != b'$' || p[1] != b'0' || p[2] != b'x' {
            return false;
        }
        let mut i = 3;
        while i < n - 1 {
            if !(p[i] == b'.' || p[i].is_ascii_hexdigit()) {
                return false;
            }
            i += 1;
        }
        true
    }
}

impl TryFrom<String> for IeeePattern {
    type Error = String;

    fn try_from(pattern: String) -> Result<Self, String> {
        if !Self::is_simple(pattern.as_bytes()) {
            return Err(format!(
                "unsupported ieee_addr pattern '{pattern}' (only ^0x...$ with . wildcards)"
            ));
        }
        Ok(Self(Cow::Owned(pattern.to_ascii_lowercase())))
    }
}

impl From<IeeePattern> for String {
    fn from(pattern: IeeePattern) -> Self {
        pattern.0.into_owned()
    }
}

/// `whiteLabel` entry with a fingerprint: devices matching it are published with this model,
/// vendor and description.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WhiteLabel {
    pub vendor: Option<String>,
    pub model: String,
    pub description: Option<String>,
    pub fingerprint: Vec<Fingerprint>,
}

/// Where a definition comes from, published as `definition.source` in `bridge/devices`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    /// The definitions shipped with this program (`--devices`).
    #[default]
    Native,
    /// User supplied definitions (`--external-devices`), like zigbee2mqtt's external converters.
    External,
    /// Generated from the device's clusters for a device without a definition (herdsman
    /// `generateDefinition`); such a device is not "supported".
    Generated,
}

impl Definition {
    /// zigbee2mqtt `Device.isSupported`: a definition that wasn't generated
    pub fn is_supported(&self) -> bool {
        self.source != Source::Generated
    }
}

impl Source {
    pub fn as_str(self) -> &'static str {
        match self {
            Source::Native => "native",
            Source::External => "external",
            Source::Generated => "generated",
        }
    }
}

/// A device definition: the matching / naming metadata plus the shared body (converters,
/// exposes, ...). A white label shares the body of its definition.
#[derive(Clone)]
pub struct Definition {
    pub zigbee_model: Vec<String>,
    pub fingerprint: Vec<Fingerprint>,
    pub model: String,
    pub vendor: String,
    pub description: String,
    pub white_label: Vec<WhiteLabel>,
    pub source: Source,
    pub body: Arc<DefinitionBody>,
}

impl std::ops::Deref for Definition {
    type Target = DefinitionBody;
    fn deref(&self) -> &DefinitionBody {
        &self.body
    }
}

#[derive(Clone, Default)]
pub struct DefinitionBody {
    pub exposes: Vec<Expose>,
    pub options: Vec<Expose>,
    pub from_zigbee: Vec<FromZigbee>,
    pub to_zigbee: Vec<ToZigbee>,
    pub configure: Vec<Action>,
    pub responders: Vec<Responder>,
    pub poll: Vec<Poll>,
    pub custom_clusters: Vec<CustomCluster>,
    pub dynamic_exposes: Vec<DynamicExposes>,
    /// Endpoint names (`m.deviceEndpoints`)
    pub endpoints: EndpointNames,
    /// `forceDeviceType`
    pub device_type: Option<DeviceType>,
    /// OTA support (`ota: true` or extra metadata for matching images)
    pub ota: Option<OtaExtraMetas>,
    /// Executed on device events (herdsman `onEvent`).
    pub on_event: Vec<crate::EventHook>,
    /// herdsman `meta.overrideHaDiscoveryPayload(payload, options)`: changes each Home Assistant
    /// discovery payload of the device (`Registry::override_ha_discovery`).
    pub ha_discovery: Option<crate::ScriptFn>,
    /// herdsman `device.customReadResponse` (`m.customTimeResponse`, ..)
    pub read_response: Option<crate::CustomReadResponse>,
    /// `m.skipDefaultResponse()` (herdsman `device.skipDefaultResponse`, set on `start`): the
    /// device's frames are not answered with a default response
    pub skip_default_response: bool,
    /// Definition meta the scene converters read.
    pub flags: crate::DefinitionFlags,
    /// Flags set only for the devices matching a condition; [`Self::flags_for`] adds them.
    pub flag_conditions: Vec<(crate::DefinitionFlag, crate::DeviceCondition)>,
    /// herdsman `version` (`None`: its default, `"0.0.0"`): configure runs again when it changes
    pub version: Option<String>,
}

/// herdsman `OtaExtraMetas`: extra matching data when a vendor does not follow the spec.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OtaExtraMetas {
    pub manufacturer_name: Option<String>,
    pub model_id: Option<String>,
    pub ota_header_string: Option<String>,
    pub hardware_version_min: Option<u16>,
    pub hardware_version_max: Option<u16>,
}

impl DefinitionBody {
    /// The definition's flags for `device`: [`Self::flags`] and those of the
    /// [`Self::flag_conditions`] the device matches.
    pub fn flags_for(&self, device: &DeviceRecord) -> crate::DefinitionFlags {
        let mut flags = self.flags;
        for (flag, condition) in &self.flag_conditions {
            if condition.matches(device) {
                flags.set(*flag);
            }
        }
        flags
    }

    /// The `fromZigbee` converters of `msg`: its cluster and message type.
    pub fn converters_of<'a>(
        &'a self,
        msg: &'a ZclMessage,
    ) -> impl Iterator<Item = &'a FromZigbee> + 'a {
        (self.from_zigbee.iter())
            .filter(|f| f.cluster == msg.cluster && f.types.contains(&msg.msg_type))
    }

    /// Port of herdsman-converters' `processExtensions` + `prepareDefinition` (`has_extend`:
    /// the definition has an `extend` list, the condition of `processExtensions`).
    pub(super) fn finalize(mut self, extends: Vec<Extend>, has_extend: bool) -> Self {
        for ext in extends {
            self.exposes.extend(ext.exposes);
            let index = self.exposes.len();
            self.dynamic_exposes.extend(
                ext.dynamic_exposes
                    .into_iter()
                    .map(|exposes| DynamicExposes { index, exposes }),
            );
            for c in ext.custom_clusters {
                // Device.addCustomCluster: a cluster with the same name gets the attributes and
                // commands added (replacing those of the same name) and the new cluster's
                // manufacturer code
                match self.custom_clusters.iter_mut().find(|e| e.name == c.name) {
                    Some(e) => {
                        merge_by_name(&mut e.attributes, c.attributes, |a| &a.name);
                        merge_by_name(&mut e.commands, c.commands, |c| &c.name);
                        merge_by_name(&mut e.commands_response, c.commands_response, |c| &c.name);
                        e.manufacturer_code = c.manufacturer_code;
                    }
                    None => self.custom_clusters.push(c),
                }
            }
            self.options.extend(ext.options);
            self.from_zigbee.extend(ext.from_zigbee);
            self.to_zigbee.extend(ext.to_zigbee);
            self.configure.extend(ext.configure);
            self.responders.extend(ext.responders);
            self.poll.extend(ext.poll);
            self.on_event.extend(ext.on_event);
            // `meta = Object.assign({}, ext.meta, meta)`: the definition's own wins
            self.ha_discovery = self.ha_discovery.take().or(ext.ha_discovery);
            self.read_response = ext.read_response.or(self.read_response);
            self.skip_default_response |= ext.skip_default_response;
            self.flags = self.flags.or(ext.flags);
            if let Some(endpoints) = ext.endpoints {
                // `meta = Object.assign({}, ext.meta, meta)`: the definition's own meta wins
                self.endpoints = EndpointNames {
                    multi_endpoint: self.endpoints.multi_endpoint || endpoints.multi_endpoint,
                    skip: if self.endpoints.skip.is_empty() {
                        endpoints.skip
                    } else {
                        self.endpoints.skip.clone()
                    },
                    ..endpoints
                };
            }
        }
        // herdsman processExtensions: the static `action` exposes become one, appended last
        // (actions of device dependent exposes stay where they are)
        if has_extend
            && self
                .exposes
                .iter()
                .any(|e| e.name.as_deref() == Some("action"))
        {
            // device dependent exposes keep their place among the remaining static ones
            for d in &mut self.dynamic_exposes {
                d.index -= self.exposes[..d.index]
                    .iter()
                    .filter(|e| e.name.as_deref() == Some("action"))
                    .count();
            }
            let mut values: Vec<Json> = vec![];
            for e in self
                .exposes
                .iter()
                .filter(|e| e.name.as_deref() == Some("action"))
            {
                if e.kind == "enum" {
                    for v in e.values.iter().flatten() {
                        let v = match v {
                            Json::String(_) => v.clone(),
                            other => json!(other.to_string()),
                        };
                        if !values.contains(&v) {
                            values.push(v);
                        }
                    }
                }
            }
            self.exposes.retain(|e| e.name.as_deref() != Some("action"));
            self.exposes.push(exposes::presets::action(values));
        }
        let mut keys: Vec<String> = self.options.iter().filter_map(|o| o.name.clone()).collect();
        // calibration / precision options derived from the exposes
        let mut extra = vec![];
        // herdsman: `exposes({isDummyDevice: true}, {})`
        let all = Definition::exposes_of(&self, None, &Payload::new());
        for e in &all {
            let Some(name) = e.name.as_deref() else {
                continue;
            };
            if e.kind != "numeric" || keys.iter().any(|k| k == name) {
                continue;
            }
            let Some(precision) = exposes::default_precision(name) else {
                continue;
            };
            if name == "voltage" && e.unit.as_deref() == Some("mV") {
                continue;
            }
            let kind = if exposes::is_percentual(name) {
                "percentual"
            } else {
                "absolute"
            };
            extra.push(exposes::presets::calibration(name, kind).with_value_step(json!(0.1)));
            if precision != 0 {
                extra.push(exposes::presets::precision(name));
            }
            keys.push(name.to_string());
        }
        self.options.extend(extra);
        // options contributed by converters (toZigbee first, like herdsman)
        let converter_options: Vec<Expose> = self
            .to_zigbee
            .iter()
            .flat_map(|t| t.options.clone())
            .chain(self.from_zigbee.iter().flat_map(|f| f.options.clone()))
            .collect();
        for o in converter_options {
            let name = o.name.clone().unwrap_or_default();
            if !keys.contains(&name) {
                keys.push(name);
                self.options.push(o);
            }
        }
        // prepareDefinition: the generic converters (`read`, `write`, `command`, ...) come
        // first, so a definition's own converters (Tuya datapoints) don't consume their keys
        self.to_zigbee
            .splice(0..0, crate::converters::generic_to_zigbee());
        self
    }
}

impl Definition {
    /// The definition published for a device matching white label `w`.
    pub fn with_white_label(&self, w: &WhiteLabel) -> Definition {
        Definition {
            model: w.model.clone(),
            vendor: w.vendor.clone().unwrap_or_else(|| self.vendor.clone()),
            description: w
                .description
                .clone()
                .unwrap_or_else(|| self.description.clone()),
            white_label: vec![],
            ..self.clone()
        }
    }

    /// The `onEvent` hooks that run on `event`.
    pub fn event_hooks(
        &self,
        event: crate::DeviceEvent,
    ) -> impl Iterator<Item = &crate::EventHook> {
        (self.on_event.iter()).filter(move |h| h.events.iter().any(|e| e.fires_on(event)))
    }

    /// Cluster / attribute names for devices of this definition.
    pub fn clusters(&self) -> protocol::zcl::Clusters<'_> {
        protocol::zcl::Clusters::new(&self.custom_clusters)
    }

    /// Exposes of a device; device dependent exposes are evaluated for `device` (`None`: like
    /// herdsman's dummy device).
    pub fn exposes_for(&self, device: Option<&DeviceRecord>) -> Vec<Expose> {
        Self::exposes_of(&self.body, device, &Payload::new())
    }

    /// [`Self::exposes_for`] with the device options (herdsman `exposes(device, options)`).
    pub fn exposes_for_with(
        &self,
        device: Option<&DeviceRecord>,
        options: &Payload,
    ) -> Vec<Expose> {
        Self::exposes_of(&self.body, device, options)
    }

    /// Static exposes with the device dependent ones inserted (`None`: herdsman's dummy device).
    fn exposes_of(
        body: &DefinitionBody,
        device: Option<&DeviceRecord>,
        options: &Payload,
    ) -> Vec<Expose> {
        let mut out = body.exposes.clone();
        for d in body.dynamic_exposes.iter().rev() {
            // a panic leaves these exposes out (logged), the definition is still published
            let items = model::util::catch_panic(|| (d.exposes)(device, options)).unwrap_or_else(
                |message| {
                    tracing::error!("Exception while calling exposes: {message}");
                    Vec::new()
                },
            );
            let at = d.index.min(out.len());
            out.splice(at..at, items);
        }
        out
    }

    /// Exposes as published in `bridge/devices` (zigbee2mqtt appends `linkquality`).
    pub fn exposes_with_linkquality(
        &self,
        device: Option<&DeviceRecord>,
        options: &Payload,
    ) -> Vec<Expose> {
        let mut e = self.exposes_for_with(device, options);
        e.push(exposes::presets::linkquality());
        e
    }

    /// The `definition` object of `bridge/devices` (without device options), as JSON.
    pub fn payload(&self, device: Option<&DeviceRecord>) -> Json {
        serde_json::to_value(self.payload_with(device, &Payload::new()))
            .expect("a definition payload serializes")
    }

    /// The `definition` object of `bridge/devices` for a device with these options (zigbee2mqtt
    /// herdsman `definition.version`: the definition's, else `"0.0.0"` (`prepareDefinition`).
    pub fn version(&self) -> &str {
        self.version.as_deref().unwrap_or("0.0.0")
    }

    /// `getDefinitionPayload`).
    pub fn payload_with(
        &self,
        device: Option<&DeviceRecord>,
        options: &Payload,
    ) -> DefinitionPayload<'_> {
        // the device option `icon` (definitions have none), with `$zigbeeModel` and `$model`
        let icon = options.get("icon").and_then(Json::as_str).map(|icon| {
            let model_id = device
                .and_then(|d| d.model_id.as_deref())
                .unwrap_or_default();
            icon.replace("$zigbeeModel", &sanitize_image_parameter(model_id))
                .replace("$model", &sanitize_image_parameter(&self.model))
        });
        DefinitionPayload {
            source: self.source,
            model: &self.model,
            vendor: &self.vendor,
            description: &self.description,
            exposes: self.exposes_with_linkquality(device, options),
            supports_ota: self.ota.is_some(),
            options: &self.options,
            version: self.version(),
            icon,
        }
    }
}

/// The `definition` object of `bridge/devices` and of the `device_interview` event (zigbee2mqtt
/// `getDefinitionPayload`).
#[derive(Debug, Serialize)]
pub struct DefinitionPayload<'a> {
    pub source: Source,
    pub model: &'a str,
    pub vendor: &'a str,
    pub description: &'a str,
    pub exposes: Vec<Expose>,
    pub supports_ota: bool,
    pub options: &'a [Expose],
    /// herdsman `version`, `"0.0.0"` by default
    pub version: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}

/// zigbee2mqtt `sanitizeImageParameter`: `/\?|&|[^a-z\d\- _./:]/gi` replaced by `-`, per UTF-16
/// code unit as the regular expression has no `u` flag.
fn sanitize_image_parameter(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if c.is_ascii_alphanumeric() || matches!(c, '-' | ' ' | '_' | '.' | '/' | ':') {
            out.push(c);
        } else {
            out.extend(std::iter::repeat_n('-', c.len_utf16()));
        }
    }
    out
}

/// herdsman's `{...existing.attributes, ...cluster.attributes}` (or commands): an entry replaces
/// the one with its name in its place, the others are added.
fn merge_by_name<T>(into: &mut Vec<T>, added: Vec<T>, name: impl Fn(&T) -> &String) {
    for c in added {
        match into.iter_mut().find(|e| name(e) == name(&c)) {
            Some(e) => *e = c,
            None => into.push(c),
        }
    }
}
