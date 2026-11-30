//! Modern extends callable from scripts (`on_off(#{..})`, `numeric(#{..})`, `light(#{..})`, ...).

use rhai::{Dynamic, Engine, Map};

use super::convert::{
    attr_name, endpoint_map, endpoint_names, err, flag, lookup_table, opt_f64, opt_u16, pair,
    strings, to_json,
};
use super::{RhaiResult, ScriptExtend};
use crate::devices::exposes::access;
use crate::devices::extends::{self, BatteryArgs, ReportingConfig};
use crate::devices::{Extend, converters, light};
use crate::protocol::zcl;

fn access_value(d: Option<&Dynamic>, default: i64) -> RhaiResult<i64> {
    let Some(d) = d else { return Ok(default) };
    if let Ok(i) = d.as_int() {
        return Ok(i);
    }
    Ok(match d.to_string().as_str() {
        "STATE" => access::STATE,
        "SET" => access::SET,
        "GET" => access::GET,
        "STATE_SET" => access::STATE_SET,
        "STATE_GET" => access::STATE_GET,
        "ALL" => access::ALL,
        other => return err(format!("unknown access '{other}'")),
    })
}

fn attribute_args(m: &Map, default_access: i64) -> RhaiResult<extends::AttributeArgs> {
    let s = |k: &str| {
        m.get(k)
            .map(ToString::to_string)
            .ok_or_else(|| format!("missing '{k}'"))
    };
    let reporting = match m.get("reporting") {
        Some(r) if r.is_map() => Some(reporting_config(
            Some(r),
            ReportingConfig {
                min: 0,
                max: 65000,
                change: 0.0,
            },
        )?),
        _ => None,
    };
    // `attribute: "name"`, an ID, or `#{ id: 0x2000, type: "uint8" }` (herdsman `{ID, type}`)
    let (attribute, data_type) = match m.get("attribute") {
        Some(a) if a.is_map() => {
            let a = a.clone().cast::<Map>();
            let id = opt_u16(&a, "id").ok_or("attribute: missing 'id'")?;
            let data_type = match a.get("type") {
                Some(t) if t.is_int() => u8::try_from(t.as_int().unwrap_or_default()).ok(),
                Some(t) => zcl::data_type_from_name(&t.to_string()),
                None => None,
            }
            .ok_or("attribute: missing or unknown 'type'")?;
            (id.to_string(), Some(data_type))
        }
        Some(a) => (attr_name(a), None),
        None => return Err("missing 'attribute'".into()),
    };
    Ok(extends::AttributeArgs {
        name: s("name")?,
        cluster: s("cluster")?,
        attribute,
        data_type,
        description: s("description")?,
        access: access_value(m.get("access"), default_access)?,
        reporting,
        entity_category: m.get("entity_category").map(ToString::to_string),
        label: m.get("label").map(ToString::to_string),
        manufacturer_code: opt_u16(m, "manufacturer_code"),
        // m.numeric / m.enumLookup `endpointNames`, m.binary `endpointName` (one or several)
        endpoint_names: m
            .get("endpoint_names")
            .or_else(|| m.get("endpoint_name"))
            .map(strings),
    })
}

/// `m.light()` / `tuyaLight()` arguments.
pub(crate) fn light_args(
    m: &Map,
    startup_default: bool,
    red_fix_default: bool,
) -> RhaiResult<light::LightArgs> {
    let d = light::LightArgs::default();
    let color_temp = match m.get("color_temp") {
        Some(ct) if ct.is_map() => {
            let ct = ct.clone().cast::<Map>();
            let range = ct
                .get("range")
                .and_then(|r| r.clone().into_array().ok())
                .unwrap_or_default();
            let n = |i: usize, def: i64| range.get(i).and_then(|v| v.as_int().ok()).unwrap_or(def);
            Some((
                [n(0, 150), n(1, 500)],
                flag(&ct, "startup", startup_default),
            ))
        }
        Some(b) if b.as_bool() == Ok(true) => Some(([150, 500], startup_default)),
        _ => None,
    };
    let color = match m.get("color") {
        Some(c) if c.is_map() => {
            let c = c.clone().cast::<Map>();
            let modes = c
                .get("modes")
                .map(strings)
                .unwrap_or_else(|| vec!["xy".into()]);
            Some(light::ColorArgs {
                modes,
                apply_red_fix: flag(&c, "apply_red_fix", red_fix_default),
                enhanced_hue: flag(&c, "enhanced_hue", false),
            })
        }
        Some(b) if b.as_bool() == Ok(true) => Some(light::ColorArgs {
            modes: vec!["xy".into()],
            apply_red_fix: red_fix_default,
            enhanced_hue: false,
        }),
        _ => None,
    };
    Ok(light::LightArgs {
        effect: flag(m, "effect", d.effect),
        power_on_behavior: flag(m, "power_on_behavior", d.power_on_behavior),
        configure_reporting: flag(m, "configure_reporting", d.configure_reporting),
        brightness: flag(m, "brightness", d.brightness),
        color_temp,
        color,
        turns_off_at_brightness1: flag(m, "turns_off_at_brightness1", false),
        move_to_level_with_on_off_disable: flag(m, "move_to_level_with_on_off_disable", false),
        // a device condition map instead of a bool: decided per device
        move_disable_when: match m.get("move_to_level_with_on_off_disable") {
            Some(c) if c.is_map() => {
                Some(super::modules::device_condition(&c.clone().cast::<Map>())?)
            }
            _ => None,
        },
        no_off_transition_when_off: flag(m, "no_off_transition_when_off", false),
        endpoint_names: m.get("endpoint_names").map(strings),
        homeassistant: m.get("homeassistant").map(to_json),
        // `levelConfig: {features}` (all features without the list)
        level_config: match m.get("level_config") {
            Some(c) if c.is_map() => Some(
                c.clone()
                    .cast::<Map>()
                    .get("features")
                    .map(strings)
                    .unwrap_or_else(|| {
                        crate::devices::exposes::ALL_LEVEL_CONFIG
                            .map(String::from)
                            .to_vec()
                    }),
            ),
            _ => None,
        },
        level_reporting: match m.get("level_reporting_config") {
            Some(r) => Some(reporting_config(
                Some(r),
                ReportingConfig {
                    min: 5,
                    max: 65000,
                    change: 1.0,
                },
            )?),
            None => None,
        },
    })
}

pub(crate) fn register_extends(engine: &mut Engine) {
    register_basic(engine);
    register_endpoints(engine);
    register_attributes(engine);
    register_metering_and_commands(engine);
    register_quirks(engine);
    register_light(engine);
    register_custom_clusters(engine);
    register_battery_helpers(engine);
}

/// On / off, identify and binding.
fn register_basic(engine: &mut Engine) {
    engine.register_fn("on_off", || extends::on_off(true, true, None, None));
    engine.register_fn("on_off", |m: Map| {
        let description = m.get("description").map(ToString::to_string);
        let mut ext = extends::on_off(
            flag(&m, "power_on_behavior", true),
            flag(&m, "configure_reporting", true),
            description.as_deref(),
            endpoint_names(&m),
        );
        // skipDuplicateTransaction: fz.on_off_skip_duplicate_transaction
        if flag(&m, "skip_duplicate_transaction", false) {
            ext.from_zigbee[0] = converters::fz_on_off_skip_duplicate_transaction();
        }
        ext
    });
    engine.register_fn("identify", || extends::identify(false));
    engine.register_fn("identify", |m: Map| {
        extends::identify(flag(&m, "is_sleepy", false))
    });
    engine.register_fn("bind_cluster", |c: &str| extends::bind_cluster(c));
    // m.bindCluster({cluster, clusterType, endpointNames}): binds on the named endpoints, else on
    // every endpoint with the cluster on that side
    engine.register_fn("bind_cluster", |m: Map| -> RhaiResult<Extend> {
        let cluster = m
            .get("cluster")
            .map(ToString::to_string)
            .ok_or("bind_cluster: missing 'cluster'")?;
        let endpoints = match m.get("endpoint_names") {
            Some(n) => crate::devices::EndpointSelector::Names(strings(n)),
            None if m.get("cluster_type").map(ToString::to_string).as_deref() == Some("output") => {
                crate::devices::EndpointSelector::OutputCluster(cluster.clone())
            }
            None => crate::devices::EndpointSelector::InputCluster(cluster.clone()),
        };
        Ok(Extend {
            configure: vec![crate::devices::Action::ForEachEndpoint {
                endpoints,
                actions: vec![crate::devices::Action::Zcl(
                    crate::devices::ZclAction::Bind {
                        endpoint: None,
                        cluster,
                    },
                )],
            }],
            ..Default::default()
        })
    });
    // an extend without its fromZigbee converters (herdsman `fzConvert: () => {}`)
    engine.register_fn("without_from_zigbee", |mut e: Extend| {
        e.from_zigbee.clear();
        e
    });
    // m.illuminance({reporting}): default reporting 10 s / 1 h / 5
    const ILLUMINANCE_REPORTING: ReportingConfig = ReportingConfig {
        min: 10,
        max: 3600,
        change: 5.0,
    };
    engine.register_fn("illuminance", || {
        extends::illuminance(Some(ILLUMINANCE_REPORTING), access::STATE_GET)
    });
    engine.register_fn("illuminance", |m: Map| -> RhaiResult<Extend> {
        let reporting = match m.get("reporting") {
            Some(r) if r.is_map() => Some(reporting_config(Some(r), ILLUMINANCE_REPORTING)?),
            Some(r) if r.as_bool() == Ok(false) => None,
            _ => Some(ILLUMINANCE_REPORTING),
        };
        Ok(extends::illuminance(
            reporting,
            access_value(m.get("access"), access::STATE_GET)?,
        ))
    });
    // m.occupancy({reporting, reportingConfig, endpointNames})
    const OCCUPANCY_REPORTING: ReportingConfig = ReportingConfig {
        min: 0,
        max: 3600,
        change: 0.0,
    };
    engine.register_fn("occupancy", || {
        extends::occupancy(Some(OCCUPANCY_REPORTING), None)
    });
    engine.register_fn("occupancy", |m: Map| -> RhaiResult<Extend> {
        let reporting = if flag(&m, "reporting", true) {
            Some(reporting_config(
                m.get("reporting_config"),
                OCCUPANCY_REPORTING,
            )?)
        } else {
            None
        };
        Ok(extends::occupancy(reporting, endpoint_names(&m)))
    });
}

/// Endpoints of the definition and local extends.
fn register_endpoints(engine: &mut Engine) {
    // m.deviceEndpoints({endpoints, multiEndpointSkip})
    engine.register_fn("device_endpoints", |m: Map| -> RhaiResult<Extend> {
        Ok(Extend {
            endpoints: Some(crate::devices::EndpointNames {
                map: endpoint_map(m.get("endpoints"))?,
                existing_only: false,
                multi_endpoint: true,
                skip: m
                    .get("multi_endpoint_skip")
                    .map(strings)
                    .unwrap_or_default(),
            }),
            ..Default::default()
        })
    });
    // a local modern extend: #{ exposes, device_exposes, options, from_zigbee, to_zigbee, configure }
    engine.register_fn("extend", |m: Map| ScriptExtend(m));
}

/// `binary(#{..})`, `numeric(#{..})` or `enum_lookup(#{..})` (herdsman `m.binary` / `m.numeric` /
/// `m.enumLookup`); vendor extends with preset arguments use it too.
pub(in crate::devices::script) fn attribute_extend(kind: &str, m: &Map) -> RhaiResult<Extend> {
    match kind {
        "binary" => Ok(extends::binary(
            attribute_args(m, access::ALL)?,
            pair(m, "value_on")?,
            pair(m, "value_off")?,
        )),
        "numeric" => {
            let num = |k: &str| m.get(k).map(to_json);
            let n = extends::NumericArgs {
                unit: m.get("unit").map(ToString::to_string),
                value_min: num("value_min"),
                value_max: num("value_max"),
                value_step: num("value_step"),
                scale: opt_f64(m, "scale"),
                precision: m
                    .get("precision")
                    .and_then(|v| v.as_int().ok())
                    .map(|p| p.clamp(0, 10) as u32),
            };
            Ok(extends::numeric(attribute_args(m, access::ALL)?, n))
        }
        _ => Ok(extends::enum_lookup(
            attribute_args(m, access::ALL)?,
            lookup_table(m.get("lookup"))?,
        )),
    }
}

/// `action_enum_lookup(#{ action_lookup, cluster, attribute, endpoint_names, button_lookup,
/// extra_actions })` (herdsman `m.actionEnumLookup`); lookups as `[name, value]` pairs keep their
/// order.
pub(in crate::devices::script) fn action_enum_lookup(m: &Map) -> RhaiResult<Extend> {
    let attribute = match m.get("attribute") {
        Some(a) if a.is_map() => {
            let a = a.clone().cast::<Map>();
            opt_u16(&a, "id")
                .ok_or("action_enum_lookup: attribute.id missing")?
                .to_string()
        }
        Some(a) => attr_name(a),
        None => return Err("action_enum_lookup: missing 'attribute'".into()),
    };
    Ok(extends::action_enum_lookup(extends::ActionLookupArgs {
        lookup: lookup_table(m.get("action_lookup"))?,
        cluster: m
            .get("cluster")
            .map(ToString::to_string)
            .ok_or("action_enum_lookup: missing 'cluster'")?,
        attribute,
        endpoint_names: m.get("endpoint_names").map(strings),
        button_lookup: match m.get("button_lookup") {
            Some(b) => Some(lookup_table(Some(b))?),
            None => None,
        },
        extra_actions: m.get("extra_actions").map(strings).unwrap_or_default(),
    }))
}

/// Generic attribute extends: binary, numeric, enum lookup and measurements.
fn register_attributes(engine: &mut Engine) {
    for kind in ["binary", "numeric", "enum_lookup"] {
        engine.register_fn(kind, move |m: Map| attribute_extend(kind, &m));
    }
    engine.register_fn("action_enum_lookup", |m: Map| action_enum_lookup(&m));
    for (name, f) in [
        (
            "temperature",
            extends::temperature as fn(Option<ReportingConfig>) -> Extend,
        ),
        ("humidity", extends::humidity),
    ] {
        engine.register_fn(name, move || f(Some(extends::MEASUREMENT_REPORTING)));
        engine.register_fn(name, move |m: Map| -> RhaiResult<Extend> {
            let reporting = match m.get("reporting") {
                Some(r) if r.is_map() => {
                    Some(reporting_config(Some(r), extends::MEASUREMENT_REPORTING)?)
                }
                Some(r) if r.as_bool() == Ok(false) => None,
                _ => Some(extends::MEASUREMENT_REPORTING),
            };
            let mut ext = f(reporting);
            // `valueMin` / `valueMax` of the numeric
            if let Some(e) = ext.exposes.first_mut() {
                if let Some(v) = m.get("value_min") {
                    e.value_min = Some(to_json(v));
                }
                if let Some(v) = m.get("value_max") {
                    e.value_max = Some(to_json(v));
                }
            }
            Ok(ext)
        });
    }
    register_pressure(engine);
}

fn register_pressure(engine: &mut Engine) {
    engine.register_fn("pressure", || {
        extends::pressure(Some(extends::PRESSURE_REPORTING), None)
    });
    engine.register_fn("pressure", |m: Map| -> RhaiResult<Extend> {
        let reporting = match m.get("reporting") {
            Some(r) if r.is_map() => Some(reporting_config(Some(r), extends::PRESSURE_REPORTING)?),
            Some(r) if r.as_bool() == Ok(false) => None,
            _ => Some(extends::PRESSURE_REPORTING),
        };
        let fz = match m.get("from_zigbee") {
            Some(f) => Some(
                f.clone()
                    .try_cast::<crate::devices::FromZigbee>()
                    .ok_or("pressure: from_zigbee must be a native converter")?,
            ),
            None => None,
        };
        Ok(extends::pressure(reporting, fz))
    });
}

/// Electricity meter and the commands of remotes.
fn register_metering_and_commands(engine: &mut Engine) {
    engine.register_fn("electricity_meter", || {
        extends::electricity_meter(extends::MeterArgs {
            configure_reporting: true,
            ..Default::default()
        })
    });
    engine.register_fn("electricity_meter", |m: Map| {
        // `ac_frequency: #{change: 125}` enables the property with a forced reportable change
        let enabled = |k: &str| {
            m.get(k)
                .is_some_and(|v| v.as_bool() == Ok(true) || v.is_map())
        };
        let changes = [
            "power",
            "voltage",
            "current",
            "energy",
            "ac_frequency",
            "produced_energy",
        ]
        .iter()
        .filter_map(|k| {
            let forced = m.get(*k)?.clone().try_cast::<Map>()?;
            Some(((*k).to_string(), opt_f64(&forced, "change")?))
        })
        .collect();
        // `current: #{ divisor: 1000, multiplier: 1 }`: a fixed scale (either defaults to 1)
        let scales = [
            "power",
            "voltage",
            "current",
            "energy",
            "ac_frequency",
            "produced_energy",
        ]
        .iter()
        .filter_map(|k| {
            let forced = m.get(*k)?.clone().try_cast::<Map>()?;
            let (d, mul) = (opt_f64(&forced, "divisor"), opt_f64(&forced, "multiplier"));
            // `forced.divisor || forced.multiplier`
            (d.is_some_and(|v| v != 0.0) || mul.is_some_and(|v| v != 0.0))
                .then(|| ((*k).to_string(), d.unwrap_or(1.0), mul.unwrap_or(1.0)))
        })
        .collect();
        extends::electricity_meter(extends::MeterArgs {
            produced_energy: enabled("produced_energy"),
            ac_frequency: enabled("ac_frequency"),
            configure_reporting: flag(&m, "configure_reporting", true),
            endpoint_names: endpoint_names(&m),
            changes,
            scales,
            electrical_measurement: m
                .get("fz_electrical_measurement")
                .and_then(|e| e.clone().try_cast::<Extend>()),
            electrical_only: m.get("cluster").map(ToString::to_string).as_deref()
                == Some("electrical"),
            disabled: ["power", "voltage", "current", "energy"]
                .iter()
                .filter(|k| m.get(**k).is_some_and(|v| v.as_bool() == Ok(false)))
                .map(|k| (*k).to_string())
                .collect(),
        })
    });
    for (name, f, defaults) in [
        (
            "commands_on_off",
            extends::commands_on_off as fn(Vec<String>, bool, Option<Vec<String>>) -> Extend,
            &["on", "off", "toggle"][..],
        ),
        (
            "commands_window_covering",
            extends::commands_window_covering,
            &["open", "close", "stop"][..],
        ),
        (
            "commands_color_ctrl",
            extends::commands_color_ctrl,
            &[
                "color_temperature_move_stop",
                "color_temperature_move_up",
                "color_temperature_move_down",
                "color_temperature_step_up",
                "color_temperature_step_down",
                "enhanced_move_to_hue_and_saturation",
                "move_to_hue_and_saturation",
                "color_hue_step_up",
                "color_hue_step_down",
                "color_saturation_step_up",
                "color_saturation_step_down",
                "color_loop_set",
                "color_temperature_move",
                "color_move",
                "hue_move",
                "hue_stop",
                "move_to_saturation",
                "move_to_hue",
                "stop_move_step",
            ][..],
        ),
        (
            "commands_level_ctrl",
            extends::commands_level_ctrl,
            &[
                "brightness_move_to_level",
                "brightness_move_up",
                "brightness_move_down",
                "brightness_step_up",
                "brightness_step_down",
                "brightness_stop",
            ][..],
        ),
    ] {
        let defaults: Vec<String> = defaults.iter().map(|s| (*s).to_string()).collect();
        let d = defaults.clone();
        engine.register_fn(name, move || f(d.clone(), true, None));
        engine.register_fn(name, move |m: Map| {
            let commands = m
                .get("commands")
                .map(strings)
                .unwrap_or_else(|| defaults.clone());
            f(commands, flag(&m, "bind", true), endpoint_names(&m))
        });
    }
}

/// Power source and check-in interval quirks.
fn register_quirks(engine: &mut Engine) {
    engine.register_fn("force_power_source", |p: &str| {
        extends::force_power_source(p)
    });
    engine.register_fn("quirk_checkin_interval", |t: i64| {
        extends::quirk_checkin_interval(t.max(0) as u64)
    });
    engine.register_fn("quirk_checkin_interval", |t: &str| -> RhaiResult<Extend> {
        let secs = extends::reporting_time(t).ok_or_else(|| format!("unknown interval '{t}'"))?;
        Ok(extends::quirk_checkin_interval(secs.into()))
    });
}

/// Lights.
fn register_light(engine: &mut Engine) {
    engine.register_fn("light", || light::light(&light::LightArgs::default()));
    engine.register_fn("light", |m: Map| -> RhaiResult<Extend> {
        Ok(light::light(&light_args(&m, true, false)?))
    });
    // vendor variants of m.light (arguments as passed to m.light, vendor defaults applied)
    // philips.m.light: `hue_effect` / `gradient` besides the m.light arguments
    engine.register_fn("philips_light", |m: Map| -> RhaiResult<Extend> {
        Ok(crate::devices::vendors::philips::philips_light(
            &light_args(&m, true, false)?,
            flag(&m, "hue_effect", true),
            flag(&m, "gradient", false),
        ))
    });
    engine.register_fn("gledopto_light", |m: Map| -> RhaiResult<Extend> {
        Ok(crate::devices::vendors::lights::gledopto_light(
            &light_args(&m, true, false)?,
        ))
    });
    engine.register_fn("ledvance_light", |m: Map| -> RhaiResult<Extend> {
        Ok(crate::devices::vendors::lights::ledvance_light(
            &light_args(&m, true, false)?,
        ))
    });
    engine.register_fn("muller_licht_light", |m: Map| -> RhaiResult<Extend> {
        Ok(crate::devices::vendors::lights::muller_licht_light(
            &light_args(&m, true, false)?,
        ))
    });
    // m.customTimeResponse("1970_UTC" | "2000_LOCAL")
    engine.register_fn(
        "custom_time_response",
        |start: &str| -> RhaiResult<Extend> {
            let time_response = match start {
                "1970_UTC" => crate::devices::TimeResponse::Unix,
                "2000_LOCAL" => crate::devices::TimeResponse::Local2000,
                other => return err(format!("custom_time_response: unknown start '{other}'")),
            };
            Ok(Extend {
                time_response: Some(time_response),
                ..Default::default()
            })
        },
    );
    engine.register_fn("custom_local_temperature_calibration_range", |_: Map| {
        custom_local_temperature_calibration_range()
    });
    // m.windowCovering({controls, stateSource, configureReporting, coverInverted, coverMode, endpointNames})
    engine.register_fn("window_covering", |m: Map| -> RhaiResult<Extend> {
        let state_source = m.get("state_source").map(ToString::to_string);
        Ok(extends::window_covering(&extends::WindowCoveringArgs {
            controls: m.get("controls").map(strings).unwrap_or_default(),
            state_from_tilt: state_source.as_deref() == Some("tilt"),
            configure_reporting: flag(&m, "configure_reporting", true),
            cover_inverted: flag(&m, "cover_inverted", false),
            cover_mode: flag(&m, "cover_mode", false),
            endpoint_names: m.get("endpoint_names").map(strings),
        }))
    });
}

/// `m.customLocalTemperatureCalibrationRange({min, max})`: redefines the calibration attribute
/// (herdsman uses the range to validate writes; writes aren't validated here).
pub(crate) fn custom_local_temperature_calibration_range() -> Extend {
    Extend {
        custom_clusters: vec![crate::devices::CustomCluster {
            id: 0x0201,
            name: "hvacThermostat".into(),
            attributes: vec![crate::devices::CustomAttribute {
                id: 0x0010,
                name: "localTemperatureCalibration".into(),
                data_type: zcl::dt::INT8,
                manufacturer_code: None,
            }],
        }],
        ..Default::default()
    }
}

/// Definition meta of the cover converters (`cover_inverted`, `state_from_tilt`,
/// `disable_report`).
pub(crate) fn cover_meta(m: &Map) -> extends::CoverMeta {
    extends::CoverMeta {
        inverted: flag(m, "cover_inverted", false),
        state_from_tilt: flag(m, "state_from_tilt", false),
        disable_report: flag(m, "disable_report", false),
    }
}

/// Custom clusters (`deviceAddCustomCluster`).
fn register_custom_clusters(engine: &mut Engine) {
    // deviceAddCustomCluster(name, id, #{ attr: #{ id, type, manufacturer_code } })
    engine.register_fn(
        "custom_cluster",
        |name: &str, id: i64, attrs: Map| -> RhaiResult<Extend> {
            let mut attributes = vec![];
            for (attr, def) in attrs {
                let def = def
                    .try_cast::<Map>()
                    .ok_or("custom_cluster: attributes must be #{ id, type }")?;
                // a type name, or herdsman's `Zcl.DataType` number
                let data_type = match def.get("type") {
                    Some(t) if t.is_int() => u8::try_from(t.as_int().unwrap_or_default()).ok(),
                    Some(t) => zcl::data_type_from_name(&t.to_string()),
                    None => None,
                }
                .ok_or_else(|| format!("unknown data type '{:?}'", def.get("type")))?;
                attributes.push(crate::devices::CustomAttribute {
                    id: opt_u16(&def, "id").ok_or("custom_cluster: attribute id missing")?,
                    name: attr.to_string(),
                    data_type,
                    manufacturer_code: opt_u16(&def, "manufacturer_code"),
                });
            }
            let id = u16::try_from(id).map_err(|_| "cluster id out of range")?;
            Ok(Extend {
                custom_clusters: vec![crate::devices::CustomCluster {
                    id,
                    name: name.into(),
                    attributes,
                }],
                ..Default::default()
            })
        },
    );
}

/// Battery helpers for script converters.
fn register_battery_helpers(engine: &mut Engine) {
    engine.register_fn(
        "battery_voltage_to_percentage",
        |v: i64, min: i64, max: i64| {
            converters::battery_voltage_to_percentage(v as f64, min as f64, max as f64)
        },
    );
    engine.register_fn(
        "battery_voltage_to_percentage",
        |v: f64, min: i64, max: i64| {
            converters::battery_voltage_to_percentage(v, min as f64, max as f64)
        },
    );
}

fn reporting_config(d: Option<&Dynamic>, default: ReportingConfig) -> RhaiResult<ReportingConfig> {
    let Some(map) = d.and_then(|d| d.clone().try_cast::<Map>()) else {
        return Ok(default);
    };
    let get = |k: &str, def: i64| {
        map.get(k)
            .and_then(|v| {
                v.as_int()
                    .ok()
                    .or_else(|| extends::reporting_time(&v.to_string()).map(i64::from))
            })
            .unwrap_or(def)
    };
    Ok(ReportingConfig {
        min: u16::try_from(get("min", default.min.into())).map_err(|_| "min out of range")?,
        max: u16::try_from(get("max", default.max.into())).map_err(|_| "max out of range")?,
        change: match map.get("change") {
            Some(v) => v
                .as_float()
                .ok()
                .or_else(|| v.as_int().ok().map(|i| i as f64))
                .ok_or("change must be a number")?,
            None => default.change,
        },
    })
}

/// A reporting config that may be `false` (no reporting).
fn optional_reporting(
    d: Option<&Dynamic>,
    default: Option<ReportingConfig>,
) -> RhaiResult<Option<ReportingConfig>> {
    match d {
        Some(v) if v.as_bool() == Ok(false) => Ok(None),
        Some(v) if v.is_map() => Ok(Some(reporting_config(
            Some(v),
            default.unwrap_or(extends::MEASUREMENT_REPORTING),
        )?)),
        _ => Ok(default),
    }
}

pub(crate) fn battery_args(m: &Map) -> RhaiResult<BatteryArgs> {
    let d = BatteryArgs::default();
    let flag = |k: &str, def: bool| m.get(k).and_then(|v| v.as_bool().ok()).unwrap_or(def);
    Ok(BatteryArgs {
        percentage: flag("percentage", d.percentage),
        voltage: flag("voltage", d.voltage),
        low_status: flag("low_status", d.low_status),
        percentage_reporting: flag("percentage_reporting", d.percentage_reporting),
        voltage_reporting: flag("voltage_reporting", d.voltage_reporting),
        dont_divide_percentage: flag("dont_divide_percentage", d.dont_divide_percentage),
        percentage_reporting_config: optional_reporting(
            m.get("percentage_reporting_config"),
            d.percentage_reporting_config,
        )?,
        voltage_reporting_config: optional_reporting(
            m.get("voltage_reporting_config"),
            d.voltage_reporting_config,
        )?,
        voltage_to_percentage: super::modules::voltage_to_percentage(m)?,
    })
}
