//! herdsman-converters `generateDefinition` (`bridge/request/device/generate_external_definition`):
//! a definition script from a device's clusters. The source is a Rhai script for
//! `--external-devices` (zigbee2mqtt generates TypeScript for its external converters).
//!
//! Attribute values herdsman reads from the device when they aren't cached (color capabilities,
//! color temperature range, measurement type, the analog and binary descriptions, ..) come from
//! the attribute cache here, with herdsman's fallbacks. herdsman also keeps a thermostat's
//! `ctrlSeqeOfOper` in the device's meta; it is read from there, not written.

use serde_json::{Value as Json, json};

use model::database::{DeviceRecord, EndpointRecord};
use protocol::types::{DeviceType, Ieee};
use protocol::zcl::cluster_name;

const GREEN_POWER_ENDPOINT: u8 = 242;
const GEN_OTA: u16 = 0x0019;

mod hvac;
mod io;
mod lights;
mod tables;
mod units;

use tables::{COLOR_ACTIONS, INPUT, OUTPUT, numeric_preset};

/// What an extender generates for the clusters it handles.
#[derive(Clone, Copy, PartialEq)]
enum Gen {
    /// a `numeric` preset (name of the preset, Rhai function for the first endpoint only)
    Numeric(&'static str),
    Battery,
    OnOffLight,
    Meter,
    Illuminance,
    Occupancy,
    IasZone,
    IasWarning,
    Covering,
    Lock,
    Identify,
    BinaryInput,
    BinaryOutput,
    AnalogInput,
    AnalogOutput,
    Thermostat,
    FanControl,
    ThermostatUi,
    LightingBallast,
    CommandsOnOff,
    CommandsLevel,
    CommandsColor,
    CommandsCovering,
}

/// A Rhai string literal: JSON's escapes, but control characters as `\uXXXX` (Rhai has no `\b`
/// or `\f`).
fn rhai_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A Rhai literal of a JSON value (maps as `#{ .. }`, `null` as `()`).
fn rhai(v: &Json) -> String {
    match v {
        Json::Object(m) if m.is_empty() => "#{}".into(),
        Json::Object(m) => {
            let parts: Vec<String> = m.iter().map(|(k, v)| format!("{k}: {}", rhai(v))).collect();
            format!("#{{ {} }}", parts.join(", "))
        }
        Json::Array(a) => format!("[{}]", a.iter().map(rhai).collect::<Vec<_>>().join(", ")),
        Json::String(s) => rhai_str(s),
        Json::Null => "()".into(),
        other => other.to_string(),
    }
}

/// `name(#{ args })`, or `name()` without arguments
fn call(name: &str, args: &Json) -> String {
    match args.as_object() {
        Some(m) if !m.is_empty() => format!("{name}({})", rhai(args)),
        _ => format!("{name}()"),
    }
}

/// One generated extend: its source and herdsman's `multiEndpointSkip`.
struct Generated {
    source: String,
    skip: Vec<String>,
    /// The extend enables OTA (`philips.m.light`'s `ota: true`), which a script gives in the
    /// definition
    ota: bool,
}

impl Generated {
    fn new(source: String) -> Self {
        Self {
            source,
            skip: vec![],
            ota: false,
        }
    }

    fn skipping(source: String, skip: &[&str]) -> Self {
        Self {
            skip: skip.iter().map(|s| (*s).to_string()).collect(),
            ..Self::new(source)
        }
    }
}

/// Everything the generator reads from a device: devices with equal inputs get the same
/// definition, so a generated definition is kept while the inputs stay the same.
#[derive(PartialEq)]
pub struct Inputs {
    /// A Green Power device's address: its definition is herdsman-converters'
    /// `generateGreenPowerDefinition`, for this device only
    green_power: Option<Ieee>,
    model_id: Option<String>,
    manuf_name: Option<String>,
    manuf_id: Option<u16>,
    /// in `epList` order
    endpoints: Vec<Endpoint>,
}

/// The attributes herdsman reads from the device when they aren't cached, taken from the
/// attribute cache here.
const CACHED: [(&str, &str); 20] = [
    ("lightingColorCtrl", "colorCapabilities"),
    ("lightingColorCtrl", "colorTempPhysicalMin"),
    ("lightingColorCtrl", "colorTempPhysicalMax"),
    ("haElectricalMeasurement", "measurementType"),
    ("closuresDoorLock", "numOfPinUsersSupported"),
    ("hvacThermostat", "ctrlSeqeOfOper"),
    ("genBinaryInput", "description"),
    ("genBinaryOutput", "description"),
    ("genAnalogInput", "description"),
    ("genAnalogInput", "applicationType"),
    ("genAnalogInput", "engineeringUnits"),
    ("genAnalogInput", "minPresentValue"),
    ("genAnalogInput", "maxPresentValue"),
    ("genAnalogInput", "resolution"),
    ("genAnalogOutput", "description"),
    ("genAnalogOutput", "applicationType"),
    ("genAnalogOutput", "engineeringUnits"),
    ("genAnalogOutput", "minPresentValue"),
    ("genAnalogOutput", "maxPresentValue"),
    ("genAnalogOutput", "resolution"),
];

/// An endpoint as the generator sees it.
#[derive(PartialEq)]
struct Endpoint {
    ep_id: u8,
    profile_id: Option<u16>,
    device_id: Option<u16>,
    in_cluster_list: Vec<u16>,
    out_cluster_list: Vec<u16>,
    /// indexed as [`CACHED`]
    cached: Vec<Option<Json>>,
    /// `device.meta.ctrlSeqeOfOper[ID]`
    stored_ctrl_seqe_of_oper: Option<f64>,
}

impl Endpoint {
    fn of(dev: &DeviceRecord, ep: &EndpointRecord) -> Self {
        let stored = (dev.meta.get("ctrlSeqeOfOper"))
            .and_then(|m| m.get(ep.ep_id.to_string()))
            .and_then(Json::as_f64);
        Self {
            ep_id: ep.ep_id,
            profile_id: ep.prof_id,
            device_id: ep.dev_id,
            in_cluster_list: ep.in_cluster_list.clone(),
            out_cluster_list: ep.out_cluster_list.clone(),
            cached: CACHED
                .iter()
                .map(|(cluster, attribute)| ep.cached_attribute(cluster, attribute).cloned())
                .collect(),
            stored_ctrl_seqe_of_oper: stored,
        }
    }

    /// `getClusterAttributeValue(endpoint, cluster, attribute, undefined)` from the cache: `None`
    /// for a value that isn't cached (or `null`).
    fn attribute(&self, cluster: &str, attribute: &str) -> Option<&Json> {
        let i = CACHED.iter().position(|k| *k == (cluster, attribute));
        debug_assert!(i.is_some(), "{cluster}.{attribute} is in CACHED");
        self.cached.get(i?)?.as_ref().filter(|v| !v.is_null())
    }

    /// [`attribute`](Self::attribute) of a number, else the fallback
    fn number(&self, cluster: &str, attribute: &str, fallback: f64) -> f64 {
        (self.attribute(cluster, attribute))
            .and_then(Json::as_f64)
            .unwrap_or(fallback)
    }

    /// [`number`](Self::number) of a bitmap
    fn bits(&self, cluster: &str, attribute: &str, fallback: u32) -> u32 {
        (self.attribute(cluster, attribute))
            .and_then(Json::as_u64)
            .and_then(|v| u32::try_from(v).ok())
            .unwrap_or(fallback)
    }

    fn supports(&self, cluster: &str) -> bool {
        (self.in_cluster_list.iter()).any(|c| cluster_name(*c) == cluster)
    }
}

impl Inputs {
    pub fn of(dev: &DeviceRecord) -> Self {
        Self {
            green_power: (dev.device_type == DeviceType::GreenPower).then_some(dev.ieee_addr),
            model_id: dev.model_id.clone(),
            manuf_name: dev.manuf_name.clone(),
            manuf_id: dev.manuf_id,
            endpoints: (dev.ep_list.iter())
                .filter_map(|e| dev.endpoint(*e))
                .map(|ep| Endpoint::of(dev, ep))
                .collect(),
        }
    }

    /// `onlyFirstDeviceEnpoint`
    fn only_first(&self, eps: &[&Endpoint]) -> bool {
        eps.len() == 1
            && self
                .endpoints
                .first()
                .is_some_and(|f| f.ep_id == eps[0].ep_id)
    }

    /// `maybeEndpointArgs`: `endpoint_names` unless only the first endpoint has the cluster
    fn endpoint_args(&self, eps: &[&Endpoint]) -> Json {
        if self.only_first(eps) {
            json!({})
        } else {
            json!({"endpoint_names": names(eps)})
        }
    }

    /// The endpoints without the Green Power one
    fn without_green_power(&self) -> impl Iterator<Item = &Endpoint> {
        (self.endpoints.iter()).filter(|e| e.ep_id != GREEN_POWER_ENDPOINT)
    }
}

fn names(eps: &[&Endpoint]) -> Vec<String> {
    eps.iter().map(|e| e.ep_id.to_string()).collect()
}

fn generate(d: &Inputs, kind: Gen, eps: &[&Endpoint]) -> Vec<Generated> {
    let one = |s: String| vec![Generated::new(s)];
    match kind {
        Gen::Numeric(preset) => {
            let (native, mut args) = numeric_preset(preset);
            match native {
                Some(f) if d.only_first(eps) => one(format!("{f}()")),
                _ => {
                    if !d.only_first(eps) {
                        args["endpoint_names"] = json!(names(eps));
                    }
                    one(call("numeric", &args))
                }
            }
        }
        Gen::Battery => one("battery()".into()),
        Gen::OnOffLight => lights::on_off_light(d, eps),
        Gen::Meter => one(meter(eps)),
        Gen::Illuminance if d.only_first(eps) => one("illuminance()".into()),
        Gen::Illuminance => one(call("illuminance", &d.endpoint_args(eps))),
        Gen::Occupancy => one(call("occupancy", &d.endpoint_args(eps))),
        Gen::IasZone => one(call(
            "ias_zone_alarm",
            &json!({"zone_type": "generic", "zone_attributes": ["alarm_1", "alarm_2", "tamper", "battery_low"]}),
        )),
        Gen::IasWarning => one("ias_warning()".into()),
        Gen::Covering => vec![Generated::skipping(
            call("window_covering", &json!({"controls": ["lift", "tilt"]})),
            &["state", "position", "tilt", "cover_mode"],
        )],
        // `extenderLock`: the first endpoint only (herdsman warns about the others)
        Gen::Lock => {
            let count = eps.first().map_or(50, |ep| {
                ep.bits("closuresDoorLock", "numOfPinUsersSupported", 50)
            });
            one(call("lock", &json!({"pin_code_count": count})))
        }
        Gen::Identify => one("identify()".into()),
        Gen::BinaryInput => one(io::binary(d, eps, io::Side::Input)),
        Gen::BinaryOutput => one(io::binary(d, eps, io::Side::Output)),
        Gen::AnalogInput => one(io::analog(d, eps, io::Side::Input)),
        Gen::AnalogOutput => one(io::analog(d, eps, io::Side::Output)),
        Gen::Thermostat => hvac::thermostat(d, eps),
        Gen::FanControl => hvac::fan_control(d, eps),
        Gen::ThermostatUi => hvac::thermostat_ui(d, eps),
        Gen::LightingBallast => one("lighting_ballast()".into()),
        Gen::CommandsOnOff => commands(d, eps, "commands_on_off", &["on", "off", "toggle"]),
        Gen::CommandsLevel => commands(
            d,
            eps,
            "commands_level_ctrl",
            &[
                "brightness_move_to_level",
                "brightness_move_up",
                "brightness_move_down",
                "brightness_step_up",
                "brightness_step_down",
                "brightness_stop",
            ],
        ),
        Gen::CommandsColor => commands(d, eps, "commands_color_ctrl", &COLOR_ACTIONS),
        Gen::CommandsCovering => commands(
            d,
            eps,
            "commands_window_covering",
            &["open", "close", "stop"],
        ),
    }
}

fn commands(d: &Inputs, eps: &[&Endpoint], f: &str, actions: &[&str]) -> Vec<Generated> {
    let source = call(f, &d.endpoint_args(eps));
    let skip: &[&str] = if d.only_first(eps) { actions } else { &[] };
    vec![Generated::skipping(source, skip)]
}

/// `extenderElectricityMeter` (first endpoint)
fn meter(eps: &[&Endpoint]) -> String {
    let ep = eps[0];
    let (metering, electrical) = (
        ep.supports("seMetering"),
        ep.supports("haElectricalMeasurement"),
    );
    let mut args = serde_json::Map::new();
    if !metering || !electrical {
        args.insert(
            "cluster".into(),
            json!(if metering { "metering" } else { "electrical" }),
        );
    }
    if !metering {
        // bit 6 of `measurementType`: DC measurement
        let kind = ep.bits("haElectricalMeasurement", "measurementType", 0);
        let dc = (kind >> 6) & 1 == 1;
        args.insert(
            "electrical_measurement_type".into(),
            json!(if dc { "dc" } else { "ac" }),
        );
    }
    if ep.ep_id != 1 {
        args.insert("endpoint_names".into(), json!([ep.ep_id.to_string()]));
    }
    call("electricity_meter", &Json::Object(args))
}

/// The clusters of `select` (input / output) mapped to the endpoints having them, in the order
/// they are first seen; only clusters an extender handles.
fn cluster_map<'a>(
    endpoints: &'a [Endpoint],
    table: &[(&[&str], Gen)],
    select: impl Fn(&Endpoint) -> &[u16],
) -> Vec<(String, Vec<&'a Endpoint>)> {
    let mut map: Vec<(String, Vec<&Endpoint>)> = vec![];
    for ep in endpoints {
        for id in select(ep) {
            let name = cluster_name(*id);
            if !table
                .iter()
                .any(|(clusters, _)| clusters.contains(&name.as_str()))
            {
                continue;
            }
            match map.iter_mut().find(|(n, _)| *n == name) {
                Some((_, eps)) => eps.push(ep),
                None => map.push((name, vec![ep])),
            }
        }
    }
    map
}

/// `generateDefinition(device).externalDefinitionSource`, as a Rhai script.
pub fn generate_source(dev: &DeviceRecord) -> String {
    Inputs::of(dev).source()
}

const HEADER: &str = "// Automatically generated definition (herdsman-converters `generateDefinition`), a\n\
    // zigbee2mqtt-rs device script: save it in the `--external-devices` directory and adjust it.\n";

impl Inputs {
    /// The extends herdsman generates, `deviceEndpoints` first for a device with several
    /// endpoints.
    fn extends(&self) -> Vec<Generated> {
        let mut generated: Vec<Generated> = vec![];
        let mut used: Vec<Gen> = vec![];
        for (table, map) in [
            (
                INPUT,
                cluster_map(&self.endpoints, INPUT, |e| &e.in_cluster_list),
            ),
            (
                OUTPUT,
                cluster_map(&self.endpoints, OUTPUT, |e| &e.out_cluster_list),
            ),
        ] {
            for (cluster, eps) in map {
                let Some((_, kind)) = table.iter().find(|(c, _)| c.contains(&cluster.as_str()))
                else {
                    continue;
                };
                // each extender once (with the endpoints of the first of its clusters)
                if used.contains(kind) {
                    continue;
                }
                used.push(*kind);
                generated.extend(generate(self, *kind, &eps));
            }
        }
        // more than one endpoint (Green Power aside): named endpoints
        let mut ids: Vec<u8> = self.without_green_power().map(|e| e.ep_id).collect();
        if ids.len() > 1 {
            // JavaScript object keys: integer keys in ascending order
            ids.sort_unstable();
            let endpoints: Vec<Json> = ids.iter().map(|id| json!([id.to_string(), id])).collect();
            let skip: Vec<&String> = generated.iter().flat_map(|g| &g.skip).collect();
            let mut args = json!({"endpoints": endpoints});
            if !skip.is_empty() {
                args["multi_endpoint_skip"] = json!(skip);
            }
            generated.insert(0, Generated::new(call("device_endpoints", &args)));
        }
        generated
    }

    /// [`generate_source`] of a device with these inputs.
    pub fn source(&self) -> String {
        if let Some(ieee) = self.green_power {
            return self.green_power_source(ieee);
        }
        let generated = self.extends();
        let extends: String = (generated.iter())
            .map(|g| format!("        {},\n", g.source))
            .collect();
        // a device that is an OTA client
        let ota = generated.iter().any(|g| g.ota)
            || (self.endpoints.iter()).any(|e| e.out_cluster_list.contains(&GEN_OTA));
        let model = rhai_str(self.model_id.as_deref().unwrap_or_default());
        let vendor = rhai_str(self.manuf_name.as_deref().unwrap_or_default());
        format!(
            "{HEADER}\n\
         device(#{{\n    zigbee_model: [{model}],\n    model: {model},\n    vendor: {vendor},\n    \
         description: \"Automatically generated definition\",\n\n    extend: [\n{extends}    ],\n{ota}}});\n",
            ota = if ota { "    ota: true,\n" } else { "" },
        )
    }

    /// herdsman-converters `generateGreenPowerDefinition`: the device's model and address as
    /// fingerprint, `genericGreenPower()`.
    fn green_power_source(&self, ieee: Ieee) -> String {
        let model = rhai_str(self.model_id.as_deref().unwrap_or_default());
        let vendor = rhai_str(self.manuf_name.as_deref().unwrap_or_default());
        let pattern = rhai_str(&format!("^{ieee}$"));
        format!(
            "{HEADER}\n\
         device(#{{\n    fingerprint: [#{{ model_id: {model}, ieee_addr: {pattern} }}],\n    \
         model: {model},\n    vendor: {vendor},\n    \
         description: \"Automatically generated definition for Green Power\",\n\n    \
         extend: [\n        generic_green_power(),\n    ],\n}});\n"
        )
    }
}
