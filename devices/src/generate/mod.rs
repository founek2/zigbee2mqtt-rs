//! herdsman-converters `generateDefinition` (`bridge/request/device/generate_external_definition`):
//! a definition script from a device's clusters. The source is a Rhai script for
//! `--external-devices` (zigbee2mqtt generates TypeScript for its external converters).
//!
//! Attribute values herdsman reads from the device when they aren't cached (color capabilities,
//! color temperature range, measurement type) come from the attribute cache here, with herdsman's
//! fallbacks.

use serde_json::{Value as Json, json};

use model::database::DeviceRecord;
use protocol::types::{DeviceType, Ieee};
use protocol::zcl::cluster_name;

/// `Zcl.ManufacturerCode.SIGNIFY_NETHERLANDS_B_V`
const SIGNIFY: u16 = 0x100b;
const GREEN_POWER_ENDPOINT: u8 = 242;

mod tables;

use crate::PayloadExt;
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
    Covering,
    Lock,
    Identify,
    /// herdsman generates an extend zigbee2mqtt-rs has no equivalent of
    Unsupported(&'static str),
    CommandsOnOff,
    CommandsLevel,
    CommandsColor,
    CommandsCovering,
}

/// A Rhai literal of a JSON value (maps as `#{ .. }`).
fn rhai(v: &Json) -> String {
    match v {
        Json::Object(m) => {
            let parts: Vec<String> = m.iter().map(|(k, v)| format!("{k}: {}", rhai(v))).collect();
            format!("#{{ {} }}", parts.join(", "))
        }
        Json::Array(a) => format!("[{}]", a.iter().map(rhai).collect::<Vec<_>>().join(", ")),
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
}

impl Generated {
    fn new(source: String) -> Self {
        Self {
            source,
            skip: vec![],
        }
    }

    fn skipping(source: String, skip: &[&str]) -> Self {
        Self {
            source,
            skip: skip.iter().map(|s| (*s).to_string()).collect(),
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
#[derive(Clone, Copy)]
enum Cached {
    ColorCapabilities,
    ColorTempPhysicalMin,
    ColorTempPhysicalMax,
    MeasurementType,
    NumOfPinUsersSupported,
}

impl Cached {
    const ALL: [Self; 5] = [
        Self::ColorCapabilities,
        Self::ColorTempPhysicalMin,
        Self::ColorTempPhysicalMax,
        Self::MeasurementType,
        Self::NumOfPinUsersSupported,
    ];

    fn key(self) -> (&'static str, &'static str) {
        match self {
            Self::ColorCapabilities => ("lightingColorCtrl", "colorCapabilities"),
            Self::ColorTempPhysicalMin => ("lightingColorCtrl", "colorTempPhysicalMin"),
            Self::ColorTempPhysicalMax => ("lightingColorCtrl", "colorTempPhysicalMax"),
            Self::MeasurementType => ("haElectricalMeasurement", "measurementType"),
            Self::NumOfPinUsersSupported => ("closuresDoorLock", "numOfPinUsersSupported"),
        }
    }
}

/// An endpoint as the generator sees it.
#[derive(PartialEq)]
struct Endpoint {
    ep_id: u8,
    in_cluster_list: Vec<u16>,
    out_cluster_list: Vec<u16>,
    /// indexed by [`Cached`]
    cached: [Option<Json>; Cached::ALL.len()],
}

impl Endpoint {
    fn cached(&self, attribute: Cached) -> Option<&Json> {
        self.cached[attribute as usize].as_ref()
    }
}

impl Inputs {
    pub fn of(dev: &DeviceRecord) -> Self {
        let endpoint = |ep: &model::database::EndpointRecord| Endpoint {
            ep_id: ep.ep_id,
            in_cluster_list: ep.in_cluster_list.clone(),
            out_cluster_list: ep.out_cluster_list.clone(),
            cached: Cached::ALL.map(|c| {
                let (cluster, attribute) = c.key();
                ep.cached_attribute(cluster, attribute).cloned()
            }),
        };
        Self {
            green_power: (dev.device_type == DeviceType::GreenPower).then_some(dev.ieee_addr),
            model_id: dev.model_id.clone(),
            manuf_name: dev.manuf_name.clone(),
            manuf_id: dev.manuf_id,
            endpoints: (dev.ep_list.iter())
                .filter_map(|e| dev.endpoint(*e))
                .map(endpoint)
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
}

fn names(eps: &[&Endpoint]) -> Vec<String> {
    eps.iter().map(|e| e.ep_id.to_string()).collect()
}

fn supports(ep: &Endpoint, cluster: &str) -> bool {
    ep.in_cluster_list
        .iter()
        .any(|c| cluster_name(*c) == cluster)
}

/// `getClusterAttributeValue` from the cache, else the fallback
fn cached_bits(ep: &Endpoint, attribute: Cached, fallback: u32) -> u32 {
    ep.cached(attribute)
        .and_then(Json::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .unwrap_or(fallback)
}

/// [`cached_bits`] for a number
fn cached(ep: &Endpoint, attribute: Cached, fallback: f64) -> f64 {
    ep.cached(attribute)
        .and_then(Json::as_f64)
        .unwrap_or(fallback)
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
        Gen::OnOffLight => on_off_light(d, eps),
        Gen::Meter => meter(eps),
        Gen::Illuminance if d.only_first(eps) => one("illuminance()".into()),
        Gen::Illuminance => one(call("illuminance", &d.endpoint_args(eps))),
        Gen::Occupancy => one(call("occupancy", &d.endpoint_args(eps))),
        Gen::IasZone => one(call(
            "ias_zone_alarm",
            &json!({"zone_type": "generic", "zone_attributes": ["alarm_1", "alarm_2", "tamper", "battery_low"]}),
        )),
        Gen::Covering => vec![Generated::skipping(
            call("window_covering", &json!({"controls": ["lift", "tilt"]})),
            &["state", "position", "tilt", "cover_mode"],
        )],
        // `extenderLock`: the first endpoint only (herdsman warns about the others)
        Gen::Lock => {
            let count = eps
                .first()
                .map_or(50, |ep| cached_bits(ep, Cached::NumOfPinUsersSupported, 50));
            one(call("lock", &json!({"pin_code_count": count})))
        }
        Gen::Identify => one("identify()".into()),
        Gen::Unsupported(extend) => one(format!(
            "// m.{extend}(): not supported by zigbee2mqtt-rs yet"
        )),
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

/// `extenderOnOffLight`: `onOff` for the endpoints without level / color control, a light per
/// light endpoint (Philips lights as `philips.m.light`).
fn on_off_light(d: &Inputs, eps: &[&Endpoint]) -> Vec<Generated> {
    let is_light = |e: &&Endpoint| supports(e, "lightingColorCtrl") || supports(e, "genLevelCtrl");
    let lights: Vec<&Endpoint> = eps.iter().copied().filter(is_light).collect();
    let on_off: Vec<&Endpoint> = eps.iter().copied().filter(|e| !is_light(e)).collect();
    let mut out = vec![];
    if !on_off.is_empty() {
        let first = d.only_first(&on_off);
        let args = if first {
            json!({})
        } else {
            json!({"endpoint_names": names(&on_off)})
        };
        let skip: &[&str] = if first {
            &["state", "on", "off", "power_on_behavior"]
        } else {
            &[]
        };
        out.push(Generated::skipping(call("on_off", &args), skip));
    }
    for ep in &lights {
        out.push(light(d, ep, &lights));
    }
    out
}

fn light(d: &Inputs, ep: &Endpoint, lights: &[&Endpoint]) -> Generated {
    let first = d.only_first(lights);
    let mut skip: Vec<&str> = if first {
        vec![
            "state",
            "on",
            "off",
            "brightness",
            "level_config",
            "power_on_behavior",
        ]
    } else {
        vec![]
    };
    let caps = if supports(ep, "lightingColorCtrl") {
        cached_bits(ep, Cached::ColorCapabilities, 31)
    } else {
        0
    };
    let (hs, enhanced, xy, temp) = (caps & 1 != 0, caps & 2 != 0, caps & 8 != 0, caps & 16 != 0);
    let philips = d.manuf_id == Some(SIGNIFY);
    let mut args = serde_json::Map::new();
    if philips {
        // philips.m.light defaults (the arguments m.light gets)
        args.set("turns_off_at_brightness1", true);
    }
    if !first {
        args.set("endpoint_names", json!(names(lights)));
    }
    if temp {
        let min = cached(ep, Cached::ColorTempPhysicalMin, 150.0);
        let max = cached(ep, Cached::ColorTempPhysicalMax, 500.0);
        args.set(
            "color_temp",
            json!({"range": [crate::number_json(min), crate::number_json(max)]}),
        );
        if first {
            skip.extend(["color_temp", "color_temp_startup"]);
        }
    }
    if xy {
        let color = if philips {
            json!({"modes": ["xy", "hs"], "enhanced_hue": true})
        } else if hs || enhanced {
            let mut c = serde_json::Map::new();
            if hs {
                c.set("modes", json!(["xy", "hs"]));
            }
            if enhanced {
                c.set("enhanced_hue", true);
            }
            Json::Object(c)
        } else {
            json!(true)
        };
        args.set("color", color);
        if first {
            skip.extend(["color", "color_mode"]);
        }
    }
    if (xy || temp) && first {
        skip.extend(["color_mode", "", "color_options"]);
    }
    if philips {
        args.set("effect", false);
        args.set("hue_effect", true);
        // herdsman doesn't pass multiEndpointSkip for philips.m.light
        return Generated::new(call("philips_light", &Json::Object(args)));
    }
    Generated::skipping(call("light", &Json::Object(args)), &skip)
}

/// `extenderElectricityMeter` (first endpoint)
fn meter(eps: &[&Endpoint]) -> Vec<Generated> {
    let ep = eps[0];
    let (metering, electrical) = (
        supports(ep, "seMetering"),
        supports(ep, "haElectricalMeasurement"),
    );
    let mut args = serde_json::Map::new();
    if !metering || !electrical {
        if metering {
            return vec![Generated::new(
                "// m.electricityMeter({cluster: \"metering\"}): not supported by zigbee2mqtt-rs yet".into(),
            )];
        }
        let kind = cached_bits(ep, Cached::MeasurementType, 0);
        if (kind >> 6) & 1 == 1 {
            return vec![Generated::new(
                "// m.electricityMeter({cluster: \"electrical\", electricalMeasurementType: \"dc\"}): not supported by zigbee2mqtt-rs yet".into(),
            )];
        }
        args.set("cluster", "electrical");
    }
    if ep.ep_id != 1 {
        args.set("endpoint_names", json!([ep.ep_id.to_string()]));
    }
    vec![Generated::new(call(
        "electricity_meter",
        &Json::Object(args),
    ))]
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

impl Inputs {
    /// [`generate_source`] of a device with these inputs.
    pub fn source(&self) -> String {
        if let Some(ieee) = self.green_power {
            return self.green_power_source(ieee);
        }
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
        let mut ids: Vec<u8> = self
            .endpoints
            .iter()
            .map(|e| e.ep_id)
            .filter(|id| *id != GREEN_POWER_ENDPOINT)
            .collect();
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
        let model = self.model_id.clone().unwrap_or_default();
        let vendor = self.manuf_name.clone().unwrap_or_default();
        let extends: String = generated
            .iter()
            .map(|g| {
                if g.source.starts_with("//") {
                    format!("        {}\n", g.source)
                } else {
                    format!("        {},\n", g.source)
                }
            })
            .collect();
        format!(
            "// Automatically generated definition (herdsman-converters `generateDefinition`), a\n\
         // zigbee2mqtt-rs device script: save it in the `--external-devices` directory and adjust it.\n\
         \n\
         device(#{{\n    zigbee_model: [{model}],\n    model: {model},\n    vendor: {vendor},\n    \
         description: \"Automatically generated definition\",\n\n    extend: [\n{extends}    ],\n}});\n",
            model = json!(model),
            vendor = json!(vendor),
        )
    }

    /// herdsman-converters `generateGreenPowerDefinition`: the device's model and address as
    /// fingerprint, `genericGreenPower()`.
    fn green_power_source(&self, ieee: Ieee) -> String {
        let model = json!(self.model_id.clone().unwrap_or_default());
        let vendor = json!(self.manuf_name.clone().unwrap_or_default());
        let pattern = json!(format!("^{ieee}$"));
        format!(
            "// Automatically generated definition (herdsman-converters `generateDefinition`), a\n\
         // zigbee2mqtt-rs device script: save it in the `--external-devices` directory and adjust it.\n\
         \n\
         device(#{{\n    fingerprint: [#{{ model_id: {model}, ieee_addr: {pattern} }}],\n    \
         model: {model},\n    vendor: {vendor},\n    \
         description: \"Automatically generated definition for Green Power\",\n\n    \
         extend: [\n        generic_green_power(),\n    ],\n}});\n"
        )
    }
}
