//! `tuya::*`: Tuya extends and datapoints.

use rhai::{Dynamic, FuncRegistration, Map, Module};

use crate::script::RhaiResult;
use crate::script::convert::{err, flag, strings, to_dyn, to_json};
use crate::script::extend_fns::light_args;
use crate::vendors;
use crate::{Action, Extend};

mod buttons;
mod dp_extends;
mod exposes;
mod thermostat;
mod weather;

pub(in crate::script) fn tuya_module() -> Module {
    let mut m = Module::new();
    m.set_sub_module("exposes", exposes::module());
    weather::register(&mut m);
    dp_extends::register(&mut m);
    buttons::register(&mut m);
    thermostat::register(&mut m);
    FuncRegistration::new("base").set_into_module(&mut m, || {
        vendors::tuya::base(&vendors::tuya::BaseOptions {
            time_start: "off".into(),
            ..Default::default()
        })
    });
    FuncRegistration::new("base").set_into_module(&mut m, |args: Map| -> RhaiResult<Extend> {
        let time_start = args
            .get("time_start")
            .map_or_else(|| "off".to_string(), ToString::to_string);
        if !["1970", "2000", "off"].contains(&time_start.as_str()) {
            return err(format!("tuya::base: invalid time_start '{time_start}'"));
        }
        Ok(vendors::tuya::base(&vendors::tuya::BaseOptions {
            time_start,
            force_time_updates: flag(&args, "force_time_updates", false),
            query_on_configure: flag(&args, "query_on_configure", false),
            bind_basic_on_configure: flag(&args, "bind_basic_on_configure", false),
            query_on_device_announce: poll_when(args.get("query_on_device_announce"), false)?,
            query_interval_secs: args
                .get("query_interval_seconds")
                .map(|v| {
                    v.as_int()
                        .map_err(|_| "query_interval_seconds must be an integer")
                })
                .transpose()?,
            dp: flag(&args, "dp", false),
        }))
    });
    register_datapoints(&mut m);
    FuncRegistration::new("fz_on_off_action")
        .set_into_module(&mut m, vendors::tuya::fz_on_off_action);
    FuncRegistration::new("led_indicator").set_into_module(&mut m, vendors::tuya::led_indicator);
    FuncRegistration::new("electricity_measurement_poll").set_into_module(&mut m, || {
        vendors::tuya::electricity_measurement_poll(
            &vendors::tuya::PollWhen::Always,
            &vendors::tuya::PollWhen::Never,
        )
    });
    FuncRegistration::new("electricity_measurement_poll").set_into_module(
        &mut m,
        |args: Map| -> RhaiResult<Extend> {
            let mut ext = vendors::tuya::electricity_measurement_poll(
                &poll_when(args.get("electrical_measurement"), true)?,
                &poll_when(args.get("metering"), false)?,
            );
            // `optionDescription`: the description of `measurement_poll_interval`
            if let Some(d) = args.get("option_description") {
                for option in &mut ext.options {
                    option.description = Some(d.to_string());
                }
            }
            Ok(ext)
        },
    );
    FuncRegistration::new("on_off").set_into_module(&mut m, |args: Map| on_off(&args));
    FuncRegistration::new("ts011f_electrical_measurement")
        .set_into_module(&mut m, vendors::tuya::ts011f_electrical_measurement);
    FuncRegistration::new("fz_power_outage_memory")
        .set_into_module(&mut m, vendors::tuya::fz_power_outage_memory);
    FuncRegistration::new("fz_switch_type").set_into_module(&mut m, vendors::tuya::fz_switch_type);
    FuncRegistration::new("tz_power_on_behavior_1")
        .set_into_module(&mut m, vendors::tuya::tz_power_on_behavior_1);
    FuncRegistration::new("tz_switch_type").set_into_module(&mut m, vendors::tuya::tz_switch_type);
    for (name, f) in [
        (
            "fz_power_on_behavior_1",
            vendors::tuya::fz_power_on_behavior_1 as fn() -> crate::FromZigbee,
        ),
        (
            "fz_power_on_behavior_2",
            vendors::tuya::fz_power_on_behavior_2,
        ),
        ("fz_indicator_mode", vendors::tuya::fz_indicator_mode),
        (
            "fz_relay_din_led_indicator",
            vendors::tuya::fz_relay_din_led_indicator,
        ),
        ("fz_legacy_switch", vendors::tuya::fz_legacy_switch),
        ("fz_moes_switch", vendors::tuya::fz_moes_switch),
        ("fz_water_leak", vendors::tuya::fz_water_leak),
        ("fz_ts0222", vendors::tuya::fz_ts0222),
        ("fz_nous_lcd_sensor", vendors::tuya::fz_nous_lcd_sensor),
        ("fz_zb003x", vendors::tuya::fz_zb003x),
        ("fz_zb003x_attr", vendors::tuya::fz_zb003x_attr),
        ("fz_zb003x_occupancy", vendors::tuya::fz_zb003x_occupancy),
        ("fz_air_quality", vendors::tuya::fz_air_quality),
        ("fz_dinrail_switch", vendors::tuya::fz_dinrail_switch),
        ("fz_tuya_dimmer", vendors::tuya::fz_tuya_dimmer),
        ("fz_tuya_light_wz5", vendors::tuya::fz_tuya_light_wz5),
        ("fz_zb006x_settings", vendors::tuya::fz_zb006x_settings),
        ("fz_ts110e", vendors::tuya::fz_ts110e),
        ("fz_led_controller", vendors::tuya::fz_led_controller),
        ("fz_cover_options", vendors::tuya::fz_cover_options),
        ("fz_cover_options_2", vendors::tuya::fz_cover_options_2),
        (
            "fz_backlight_mode_off_on",
            vendors::tuya::fz_backlight_mode_off_on,
        ),
        (
            "fz_switch_type_curtain",
            vendors::tuya::fz_switch_type_curtain,
        ),
        ("fz_ts110e_light_type", vendors::tuya::fz_ts110e_light_type),
        (
            "fz_ts110e_switch_type",
            vendors::tuya::fz_ts110e_switch_type,
        ),
        (
            "fz_ts110e_light_or_switch_type",
            vendors::tuya::fz_ts110e_light_or_switch_type,
        ),
    ] {
        FuncRegistration::new(name).set_into_module(&mut m, f);
    }
    for (name, f) in [
        (
            "tz_power_on_behavior_2",
            vendors::tuya::tz_power_on_behavior_2 as fn() -> crate::ToZigbee,
        ),
        (
            "tz_backlight_indicator_mode_1",
            vendors::tuya::tz_backlight_indicator_mode_1,
        ),
        (
            "tz_backlight_indicator_mode_2",
            vendors::tuya::tz_backlight_indicator_mode_2,
        ),
        (
            "tz_relay_din_led_indicator",
            vendors::tuya::tz_relay_din_led_indicator,
        ),
        ("tz_do_not_disturb", vendors::tuya::tz_do_not_disturb),
        (
            "tz_legacy_switch_state",
            vendors::tuya::tz_legacy_switch_state,
        ),
        ("tz_moes_switch", vendors::tuya::tz_moes_switch),
        ("tz_nous_lcd_sensor", vendors::tuya::tz_nous_lcd_sensor),
        ("tz_zb003x", vendors::tuya::tz_zb003x),
        ("tz_tuya_dimmer_state", vendors::tuya::tz_tuya_dimmer_state),
        ("tz_tuya_dimmer_level", vendors::tuya::tz_tuya_dimmer_level),
        ("tz_tuya_light_wz5", vendors::tuya::tz_tuya_light_wz5),
        ("tz_zb006x_settings", vendors::tuya::tz_zb006x_settings),
        ("tz_data_point_test", vendors::tuya::tz_data_point_test),
        (
            "tz_ts110e_onoff_brightness",
            vendors::tuya::tz_ts110e_onoff_brightness,
        ),
        ("tz_ts110e_options", vendors::tuya::tz_ts110e_options),
        ("tz_led_controller", vendors::tuya::tz_led_controller),
        ("tz_cover_calibration", vendors::tuya::tz_cover_calibration),
        ("tz_cover_reversal", vendors::tuya::tz_cover_reversal),
        (
            "tz_moes_cover_calibration",
            vendors::tuya::tz_moes_cover_calibration,
        ),
        (
            "tz_switch_type_curtain",
            vendors::tuya::tz_switch_type_curtain,
        ),
        ("tz_led_control", vendors::tuya::tz_led_control),
        ("tz_ts0504b_color", vendors::tuya::tz_ts0504b_color),
        ("tz_local_led_control", vendors::tuya::tz_local_led_control),
        (
            "tz_ts110e_light_onoff_brightness",
            vendors::tuya::tz_ts110e_light_onoff_brightness,
        ),
    ] {
        FuncRegistration::new(name).set_into_module(&mut m, f);
    }
    FuncRegistration::new("magic_packet").set_into_module(&mut m, vendors::tuya::magic_packet);
    // `tuya.configureMagicPacket(device, coordinatorEndpoint)` in a configure
    FuncRegistration::new("configure_magic_packet")
        .set_into_module(&mut m, vendors::tuya::configure_magic_packet);
    FuncRegistration::new("common_private_cluster")
        .set_into_module(&mut m, vendors::tuya::common_private_cluster);
    FuncRegistration::new("light").set_into_module(&mut m, tuya_light);
    // covers
    FuncRegistration::new("legacy_cover").set_into_module(&mut m, vendors::tuya::legacy_cover);
    FuncRegistration::new("fz_legacy_cover")
        .set_into_module(&mut m, vendors::tuya::fz_legacy_cover);
    FuncRegistration::new("tz_legacy_cover_control")
        .set_into_module(&mut m, vendors::tuya::tz_legacy_cover_control);
    FuncRegistration::new("tz_legacy_cover_options")
        .set_into_module(&mut m, vendors::tuya::tz_legacy_cover_options);
    FuncRegistration::new("cover_cluster").set_into_module(&mut m, || Extend {
        custom_clusters: vec![vendors::tuya::cover_cluster()],
        ..Default::default()
    });
    FuncRegistration::new("ts130f").set_into_module(&mut m, vendors::tuya::ts130f);
    FuncRegistration::new("cover_switch_type")
        .set_into_module(&mut m, vendors::tuya::cover_switch_type);
    FuncRegistration::new("fz_ts130f_cover_position").set_into_module(&mut m, |o: Map| {
        vendors::tuya::fz_ts130f_cover_position(crate::script::extend_fns::cover_meta(&o))
    });
    FuncRegistration::new("tz_ts130f_cover_position").set_into_module(&mut m, |o: Map| {
        vendors::tuya::tz_ts130f_cover_position(crate::script::extend_fns::cover_meta(&o))
    });
    // lonsonho.ts `qsZigbeeC03Fz` / `qsZigbeeC03Tz`
    FuncRegistration::new("qs_zigbee_c03_cover").set_into_module(&mut m, |o: Map| {
        vendors::tuya::qs_zigbee_c03_cover(crate::script::extend_fns::cover_meta(&o))
    });
    FuncRegistration::new("light").set_into_module(&mut m, || tuya_light(Map::new()));
    // datapoints
    for (name, v) in [
        ("DP_RAW", vendors::tuya::dp_type::RAW),
        ("DP_BOOL", vendors::tuya::dp_type::BOOL),
        ("DP_VALUE", vendors::tuya::dp_type::VALUE),
        ("DP_STRING", vendors::tuya::dp_type::STRING),
        ("DP_ENUM", vendors::tuya::dp_type::ENUM),
        ("DP_BITMAP", vendors::tuya::dp_type::BITMAP),
    ] {
        m.set_var(name, i64::from(v));
    }
    // `tuya.valueConverter.thermostatScheduleDayMultiDP.to(v)`: `[0, hour, minute, temp_hi,
    // temp_lo] * 4` of "06:00/19.0 09:00/16.0 16:00/25.0 23:30/16.0"
    FuncRegistration::new("schedule_day_to")
        .set_into_module(&mut m, |v: Dynamic| -> RhaiResult<rhai::Blob> {
            schedule_day_to(&v, &Map::new())
        });
    // `thermostatScheduleDayMultiDPWithDayNumber(day, transitions, {scale, minTemperature,
    // maxTemperature}).to(v)`, options `#{ day, transitions, scale, min_temperature,
    // max_temperature }`: the bytes as an array, which a converter's `to` returns as it is
    FuncRegistration::new("schedule_day_to").set_into_module(
        &mut m,
        |v: Dynamic, options: Map| -> RhaiResult<rhai::Array> {
            let data = schedule_day_to(&v, &options)?;
            Ok(data
                .into_iter()
                .map(|b| Dynamic::from_int(i64::from(b)))
                .collect())
        },
    );
    // `thermostatScheduleDayMultiDPWithTransitionCount(transitions, {scale}).from(v)`
    FuncRegistration::new("schedule_day_from").set_into_module(
        &mut m,
        |v: rhai::Array, options: Map| -> RhaiResult<String> {
            let (_, transitions, range) = schedule_day_options(&options)?;
            let v = crate::script::convert::wrapped_bytes(&v);
            Ok(vendors::tuya::schedule_from(&v, transitions, range))
        },
    );
    FuncRegistration::new("dp_value").set_into_module(&mut m, |dp: Dynamic| {
        to_dyn(&vendors::tuya::data_value(&to_json(&dp)))
    });
    // `ep.command("manuSpecificTuya", "mcuSyncTime", {UTC, local time}, {disableDefaultResponse: true})`
    FuncRegistration::new("sync_time")
        .set_into_module(&mut m, vendors::tuya::sync_time_without_default_response);
    FuncRegistration::new("send_dp")
        .set_into_module(&mut m, |dp: i64, datatype: i64, value: Dynamic| {
            send_dp(dp, datatype, &value, &Map::new())
        });
    // legacy.ts `isCoverInverted(manufacturerName)`
    FuncRegistration::new("legacy_cover_inverted").set_into_module(
        &mut m,
        |manufacturer: Dynamic| {
            vendors::tuya::is_cover_inverted(manufacturer.into_immutable_string().ok().as_deref())
        },
    );
    // legacy.ts `getCoverStateEnums(manufacturerName)`: #{ close, open, stop }
    FuncRegistration::new("legacy_cover_state_enums").set_into_module(
        &mut m,
        |manufacturer: Dynamic| {
            let [close, open, stop] = vendors::tuya::cover_state_enums(
                manufacturer.into_immutable_string().ok().as_deref(),
            );
            let mut map = Map::new();
            for (name, v) in [("close", close), ("open", open), ("stop", stop)] {
                map.insert(name.into(), Dynamic::from(i64::from(v)));
            }
            map
        },
    );
    // `sendDataPoints(entity, [dpValueFrom*(dp, value), ..])`: several datapoints in one command
    FuncRegistration::new("send_dps").set_into_module(&mut m, send_dps);
    // `sendDataPoint*(entity, dp, value, "sendData")`: #{ send_command: "sendData" }
    FuncRegistration::new("send_dp").set_into_module(
        &mut m,
        |dp: i64, datatype: i64, value: Dynamic, options: Map| {
            send_dp(dp, datatype, &value, &options)
        },
    );
    m
}

/// `tuya::send_dp(dp, datatype, value, #{ send_command, seq, legacy })`: herdsman `sendDataPoint*`,
/// sent with `dataRequest` unless `send_command` names another command, with transaction number
/// `seq` when given; `legacy: true` encodes a value datapoint as legacy.ts does.
fn send_dp(dp: i64, datatype: i64, value: &Dynamic, options: &Map) -> RhaiResult<Action> {
    let (dp, datatype) = (
        u8::try_from(dp).map_err(|_| "dp out of range")?,
        u8::try_from(datatype).map_err(|_| "datatype out of range")?,
    );
    let cmd = match options.get("send_command") {
        None => vendors::tuya::SendCommand::DataRequest,
        Some(c) => c.to_string().parse().map_err(|e| format!("{e}"))?,
    };
    let seq = match options.get("seq") {
        None => None,
        Some(s) => Some(
            s.as_int()
                .ok()
                .and_then(|s| u16::try_from(s).ok())
                .ok_or("send_dp: seq must be 0..65535")?,
        ),
    };
    let legacy = options
        .get("legacy")
        .is_some_and(|l| l.as_bool() == Ok(true));
    let send = if legacy {
        vendors::tuya::send_legacy_datapoint
    } else {
        vendors::tuya::send_datapoint_with
    };
    send(dp, datatype, &to_json(value), cmd, seq).map_err(|e| e.to_string().into())
}

/// `tuya::send_dps([[dp, datatype, value], ..])`: herdsman `sendDataPoints` with `dataRequest`.
fn send_dps(values: rhai::Array) -> RhaiResult<Action> {
    let mut dp_values = Vec::with_capacity(values.len());
    for entry in values {
        let entry = entry
            .into_array()
            .map_err(|_| "send_dps: each datapoint is [dp, datatype, value]")?;
        let [dp, datatype, value] = entry.as_slice() else {
            return Err("send_dps: each datapoint is [dp, datatype, value]".into());
        };
        let byte = |v: &Dynamic, what: &str| {
            v.as_int()
                .ok()
                .and_then(|v| u8::try_from(v).ok())
                .ok_or_else(|| format!("send_dps: {what} out of range"))
        };
        let (dp, datatype) = (byte(dp, "dp")?, byte(datatype, "datatype")?);
        dp_values.push(
            vendors::tuya::datapoint_value(dp, datatype, &to_json(value))
                .map_err(|e| e.to_string())?,
        );
    }
    Ok(vendors::tuya::send_datapoints(
        dp_values,
        vendors::tuya::SendCommand::DataRequest,
    ))
}

/// `tuya::datapoints([[dp, key, converter, #{ optimistic }], ...])` (herdsman
/// `meta.tuyaDatapoints` with `tuyaBase({dp: true})`), `tuya::enum_(n)` (`tuya.enum(n)`) and
/// `tuya::with_state(value, #{ .. })`.
fn register_datapoints(m: &mut Module) {
    FuncRegistration::new("enum_").set_into_module(m, |n: i64| {
        let mut map = Map::new();
        map.insert(vendors::tuya::ENUM_KEY.into(), Dynamic::from(n));
        map
    });
    // herdsman's `meta.state.x = ..` and `publish({..})` in a converter's `from`
    FuncRegistration::new("with_state").set_into_module(m, |value: Dynamic, state: Map| {
        crate::script::WithState { value, state }
    });
    fn entries(table: rhai::Array) -> RhaiResult<Vec<vendors::tuya::Datapoint>> {
        table
            .into_iter()
            .map(|e| {
                datapoint(
                    e.into_array()
                        .map_err(|t| format!("tuya::datapoints: entry is {t}"))?,
                )
            })
            .collect()
    }
    FuncRegistration::new("datapoints").set_into_module(
        m,
        |table: rhai::Array| -> RhaiResult<Extend> {
            Ok(vendors::tuya::datapoints(entries(table)?))
        },
    );
    // TS0301_dual_rail: `tzLocal.dualRailDatapoints` instead of `tuya.tz.datapoints`
    FuncRegistration::new("dual_rail_datapoints").set_into_module(
        m,
        |table: rhai::Array| -> RhaiResult<Extend> {
            Ok(vendors::tuya::dual_rail_datapoints(entries(table)?))
        },
    );
    // `meta.tuyaSendCommand`: #{ send_command: "sendData" }
    FuncRegistration::new("datapoints").set_into_module(
        m,
        |table: rhai::Array, options: Map| -> RhaiResult<Extend> {
            let cmd = match options.get("send_command") {
                None => vendors::tuya::SendCommand::DataRequest,
                Some(c) => c.to_string().parse().map_err(|e| format!("{e}"))?,
            };
            Ok(vendors::tuya::datapoints_with(entries(table)?, cmd))
        },
    );
}

fn datapoint(e: rhai::Array) -> RhaiResult<vendors::tuya::Datapoint> {
    let dp = e
        .first()
        .and_then(|d| d.as_int().ok())
        .and_then(|d| u8::try_from(d).ok())
        .ok_or("tuya::datapoints: dp must be 0..255")?;
    let key = e.get(1).filter(|k| !k.is_unit()).map(ToString::to_string);
    let converter = match e.get(2) {
        None => None,
        Some(c) if c.is_unit() => None,
        Some(c) => Some(value_converter(c)?),
    };
    let options = e.get(3).and_then(|o| o.clone().try_cast::<Map>());
    let optimistic = options
        .as_ref()
        .and_then(|o| o.get("optimistic").and_then(|v| v.as_bool().ok()))
        .unwrap_or(true);
    let skip = match options
        .as_ref()
        .and_then(|o| o.get("skip"))
        .map(ToString::to_string)
    {
        None => None,
        Some(s) if s == "state_on_and_brightness_present" => {
            Some(vendors::tuya::Skip::StateOnAndBrightnessPresent)
        }
        Some(s) => return Err(format!("tuya::datapoints: unknown skip '{s}'").into()),
    };
    Ok(vendors::tuya::Datapoint {
        dp,
        key,
        converter,
        optimistic,
        skip,
    })
}

/// The entries of a `lookup` table: bools, numbers or `tuya::enum_(n)`.
/// A lookup table: a map, or `[[key, value], ..]` for herdsman's key order (a map's keys are
/// sorted; the order names the first key of a value and the keys of an error).
fn lookup_table(table: Dynamic) -> RhaiResult<Vec<(String, vendors::tuya::LookupValue)>> {
    use vendors::tuya::LookupValue;
    const SHAPE: &str = "tuya::datapoints: a lookup is a map or [[key, value], ..]";
    let entries: Vec<(String, Dynamic)> = if table.is_map() {
        let map = table.cast::<Map>();
        map.into_iter().map(|(k, v)| (k.to_string(), v)).collect()
    } else {
        let list = table.into_array().map_err(|_| SHAPE)?;
        list.into_iter()
            .map(|pair| match &pair.into_array().map_err(|_| SHAPE)?[..] {
                [k, v] if k.is_string() => Ok((k.to_string(), v.clone())),
                _ => Err(SHAPE.into()),
            })
            .collect::<RhaiResult<_>>()?
    };
    entries
        .into_iter()
        .map(|(k, v)| {
            let value = if let Ok(b) = v.as_bool() {
                LookupValue::Bool(b)
            } else if v.is_string() {
                LookupValue::Str(v.to_string())
            } else if let Some(n) = vendors::tuya::enum_of(&to_json(&v)) {
                LookupValue::Enum(n.map_err(|e| e.to_string())?)
            } else {
                LookupValue::Number(to_json(&v).as_f64().ok_or(
                    "tuya::datapoints: lookup value must be a bool, number, string or tuya::enum_",
                )?)
            };
            Ok((k, value))
        })
        .collect()
}

/// `#{ mode_map: #{ from: #{ "0": #{ running_mode, system_mode, preset } }, to: #{ auto: .. } } }`
/// (`thermostatSystemModeAndPresetMap({fromMap, toMap})`).
fn mode_map(m: &Map) -> RhaiResult<vendors::tuya::ModeMap> {
    use vendors::tuya::{ModeMap, ModeState};
    let map_of = |key: &str| {
        m.get(key)
            .and_then(|t| t.clone().try_cast::<Map>())
            .unwrap_or_default()
    };
    let from = map_of("from")
        .into_iter()
        .map(|(k, v)| {
            let state = v
                .try_cast::<Map>()
                .ok_or("tuya::datapoints: mode_map from values must be maps")?;
            let field = |f: &str| state.get(f).map(ToString::to_string);
            let state = ModeState {
                running_mode: field("running_mode"),
                system_mode: field("system_mode"),
                preset: field("preset"),
            };
            Ok((k.to_string(), state))
        })
        .collect::<RhaiResult<_>>()?;
    Ok(ModeMap {
        from,
        to: lookup_table(Dynamic::from_map(map_of("to")))?,
    })
}

/// `#{ lookup: #{..}, when: [#{ option: "invert_cover", lookup: #{..} }, #{ device: #{..},
/// lookup: #{..} }], fallback: v }`: herdsman's `lookup((options, device) => ..)`, the table of the
/// first case that holds (a truthy device option, a device condition), else `lookup`.
fn conditional_lookup(map: &Map, cases: &Dynamic) -> RhaiResult<vendors::tuya::ConditionalLookup> {
    use vendors::tuya::LookupCase;
    let table = |m: &Map| -> RhaiResult<vendors::tuya::LookupTable> {
        let t = m.get("lookup").cloned();
        lookup_table(t.ok_or("tuya::datapoints: lookup `when` needs a `lookup` table")?)
    };
    let cases = cases
        .clone()
        .into_array()
        .map_err(|_| "tuya::datapoints: lookup `when` must be an array")?
        .into_iter()
        .map(|c| {
            let c = c
                .try_cast::<Map>()
                .ok_or("tuya::datapoints: lookup `when` holds maps")?;
            let case = match (c.get("option"), c.get("device")) {
                (Some(o), None) => LookupCase::Option(o.to_string()),
                (None, Some(d)) => {
                    let d = d
                        .clone()
                        .try_cast::<Map>()
                        .ok_or("lookup `when`: device must be a map")?;
                    LookupCase::Device(super::device_condition(&d)?)
                }
                _ => {
                    return Err("tuya::datapoints: lookup `when` takes `option` or `device`".into());
                }
            };
            Ok((case, table(&c)?))
        })
        .collect::<RhaiResult<_>>()?;
    Ok(vendors::tuya::ConditionalLookup {
        cases,
        otherwise: table(map)?,
        fallback: map.get("fallback").map(to_json),
    })
}

/// A converter: herdsman's name (`"divideBy10"`), or `#{ lookup: #{..} }`,
/// `#{ divide_by: n }`, `#{ multiply_by: n }`, `#{ scale: [min1, max1, min2, max2] }`,
/// `#{ true_false: n }`, `#{ static_value: v }`, `#{ phase_variant2_with_phase: "a" }`,
/// `#{ divide_by_with_limits: [value, min, max] }`,
/// `#{ lookup: #{..}, fallback: v }`, `#{ lookup: #{..}, when: [..] }`, `#{ mode_map: #{ from, to } }`, `#{ utf8_bytes: n }`,
/// `#{ threshold_blocks: [[code, name], ..] }`
fn threshold_blocks(blocks: &Dynamic) -> RhaiResult<Vec<(u8, String)>> {
    const SHAPE: &str = "threshold_blocks must be [[code, name], ..]";
    let blocks = blocks.clone().into_array().map_err(|_| SHAPE)?;
    blocks
        .into_iter()
        .map(|b| {
            let b = b.into_array().map_err(|_| SHAPE)?;
            match &b[..] {
                [code, name] if name.is_string() => {
                    let code = code.as_int().ok().and_then(|c| u8::try_from(c).ok());
                    Ok((code.ok_or(SHAPE)?, name.to_string()))
                }
                _ => Err(SHAPE.into()),
            }
        })
        .collect()
}

/// `#{ char_codes: n }` and `#{ from: converter, to: converter }` (the sides of inline functions;
/// a side may be a closure, `from: |v, meta| ..` / `to: |v, meta| ..`).
fn value_converter(c: &Dynamic) -> RhaiResult<vendors::tuya::ValueConverter> {
    use vendors::tuya::ValueConverter;
    if c.is_string() {
        let name = c.to_string();
        return ValueConverter::named(&name)
            .ok_or_else(|| format!("tuya::datapoints: unknown value converter '{name}'").into());
    }
    let map = c
        .clone()
        .try_cast::<Map>()
        .ok_or("tuya::datapoints: converter must be a name or a map")?;
    if let Some(cases) = map.get("when") {
        return conditional_lookup(&map, cases).map(|l| ValueConverter::LookupWhen(Box::new(l)));
    }
    if let Some(table) = map.get("lookup").cloned() {
        return Ok(ValueConverter::Lookup {
            table: lookup_table(table)?,
            fallback: map.get("fallback").map(to_json),
        });
    }
    if let Some(modes) = map
        .get("mode_map")
        .and_then(|t| t.clone().try_cast::<Map>())
    {
        return mode_map(&modes).map(ValueConverter::SystemModeAndPresetMap);
    }
    if let Some(n) = map.get("divide_by") {
        return Ok(ValueConverter::DivideBy(
            to_json(n).as_f64().ok_or("divide_by must be a number")?,
        ));
    }
    if let Some(l) = map.get("divide_by_with_limits") {
        let l = l
            .clone()
            .into_array()
            .map_err(|_| "divide_by_with_limits must be [value, min, max]")?;
        let n: Vec<f64> = l
            .iter()
            .map(|x| {
                to_json(x)
                    .as_f64()
                    .ok_or("divide_by_with_limits: not a number")
            })
            .collect::<Result<_, _>>()?;
        let [value, min, max] = n[..] else {
            return err("divide_by_with_limits must be [value, min, max]".to_string());
        };
        return Ok(ValueConverter::DivideByWithLimits { value, min, max });
    }
    if let Some(blocks) = map.get("threshold_blocks") {
        return threshold_blocks(blocks).map(ValueConverter::ThresholdBlocks);
    }
    if let Some(p) = map.get("phase_variant2_with_phase") {
        return Ok(ValueConverter::PhaseVariant2WithPhase(p.to_string()));
    }
    let number = |v: &Dynamic, what: &str| -> RhaiResult<f64> {
        to_json(v)
            .as_f64()
            .ok_or_else(|| format!("{what} must be a number").into())
    };
    if let Some(day) = map.get("schedule_day") {
        let mut options = map.clone();
        options.insert("day".into(), day.clone());
        let (day, transitions, range) = schedule_day_options(&options)?;
        return Ok(ValueConverter::ScheduleDay {
            day,
            transitions,
            range,
        });
    }
    if let Some(mode) = map.get("power_state") {
        return Ok(ValueConverter::PowerState(mode.to_string()));
    }
    if let Some(modes) = map.get("powered_mode") {
        let modes = modes
            .read_lock::<rhai::Array>()
            .ok_or("powered_mode must be a list of modes")?;
        return Ok(ValueConverter::PoweredMode {
            modes: modes.iter().map(ToString::to_string).collect(),
            fallback: map.get("fallback").map(ToString::to_string),
        });
    }
    type DayConverter = fn(u8) -> ValueConverter;
    let day_converters: [(&str, DayConverter); 2] = [
        ("trv602z_schedule_day", |day| {
            ValueConverter::Trv602zSchedule { day: Some(day) }
        }),
        ("pilot_wire_schedule_day", |day| {
            ValueConverter::PilotWireSchedule { day }
        }),
    ];
    for (key, converter) in day_converters {
        if let Some(day) = map.get(key) {
            let day = day.as_int().ok().and_then(|d| u8::try_from(d).ok());
            return Ok(converter(
                day.ok_or_else(|| format!("{key} must be 0..255"))?,
            ));
        }
    }
    if let Some(k) = map.get("system_mode_and_preset") {
        return Ok(ValueConverter::SystemModeAndPreset {
            to_preset: k.to_string() == "preset",
        });
    }
    if map.contains_key("tv02_preset") {
        return Ok(ValueConverter::Tv02Preset);
    }
    if let Some(v) = map.get("hex_utf8") {
        let truncate = v.as_int().ok().and_then(|n| usize::try_from(n).ok());
        return Ok(ValueConverter::HexUtf8 { truncate });
    }
    for (key, variant) in [
        (
            "utf8_bytes",
            ValueConverter::Utf8Bytes as fn(usize) -> ValueConverter,
        ),
        ("char_codes", ValueConverter::CharCodes),
    ] {
        if let Some(n) = map.get(key) {
            let n = n.as_int().ok().and_then(|n| usize::try_from(n).ok());
            return Ok(variant(n.ok_or_else(|| format!("{key} must be a length"))?));
        }
    }
    if map.contains_key("from") || map.contains_key("to") {
        let side = |key: &str| -> RhaiResult<Option<Box<ValueConverter>>> {
            match map.get(key) {
                Some(c) if c.is_fnptr() => {
                    let f = crate::script::call::closure_of(c.clone().cast::<rhai::FnPtr>())?;
                    Ok(Some(Box::new(ValueConverter::Script(f))))
                }
                Some(c) if !c.is_unit() => Ok(Some(Box::new(value_converter(c)?))),
                _ => Ok(None),
            }
        };
        if let Some(key) = map.get("result_key") {
            let from = side("from")?.ok_or("result_key needs a from converter")?;
            return Ok(ValueConverter::Keyed {
                key: key.to_string(),
                from,
            });
        }
        return Ok(ValueConverter::Split {
            from: side("from")?,
            to: side("to")?,
        });
    }
    if let Some(v) = map.get("static_value") {
        return Ok(ValueConverter::Static(to_json(v)));
    }
    if let Some(n) = map.get("multiply_by") {
        return Ok(ValueConverter::MultiplyBy(number(n, "multiply_by")?));
    }
    if let Some(n) = map.get("true_false") {
        return Ok(ValueConverter::TrueFalse(number(n, "true_false")?));
    }
    if let Some(r) = map.get("scale") {
        let r = r
            .clone()
            .into_array()
            .map_err(|_| "scale must be [min1, max1, min2, max2]")?;
        let v: Vec<f64> = r
            .iter()
            .map(|x| number(x, "scale"))
            .collect::<RhaiResult<_>>()?;
        let range: [f64; 4] = v
            .try_into()
            .map_err(|_| "scale must be [min1, max1, min2, max2]")?;
        return Ok(ValueConverter::Scale(range));
    }
    err("tuya::datapoints: unknown value converter map".to_string())
}

/// `electricalMeasurement` / `metering` of `electricity_measurement_poll`: a bool or a device
/// condition (`#{ manufacturer_name, app_version, sw_build_id }`).
fn poll_when(v: Option<&Dynamic>, default: bool) -> RhaiResult<vendors::tuya::PollWhen> {
    use vendors::tuya::PollWhen;
    Ok(match v {
        None => {
            if default {
                PollWhen::Always
            } else {
                PollWhen::Never
            }
        }
        Some(v) => match v.as_bool() {
            Ok(true) => PollWhen::Always,
            Ok(false) => PollWhen::Never,
            Err(_) => {
                let c = v
                    .clone()
                    .try_cast::<Map>()
                    .ok_or("expected a bool or a device condition map")?;
                PollWhen::If(Box::new(super::zcl::device_condition(&c)?))
            }
        },
    })
}

/// A `tuyaOnOff` feature: `true` / `false`, `#{ if_manufacturer: [..] }` or
/// `#{ unless_manufacturer: [..] }` (herdsman's manufacturer predicates).
fn feature(args: &Map, key: &str) -> RhaiResult<vendors::tuya::Feature> {
    use vendors::tuya::Feature;
    let Some(v) = args.get(key) else {
        return Ok(Feature::Off);
    };
    if let Ok(b) = v.as_bool() {
        return Ok(if b { Feature::On } else { Feature::Off });
    }
    let m = v
        .clone()
        .try_cast::<Map>()
        .ok_or_else(|| format!("tuya::on_off: {key} must be a bool or a map"))?;
    let names = |k: &str| m.get(k).map(strings);
    match (names("if_manufacturer"), names("unless_manufacturer")) {
        (Some(n), None) => Ok(Feature::If(n)),
        (None, Some(n)) => Ok(Feature::Unless(n)),
        _ => err(format!(
            "tuya::on_off: {key} needs if_manufacturer or unless_manufacturer"
        )),
    }
}

/// `tuya.modernExtend.tuyaOnOff({...})`
fn on_off(args: &Map) -> RhaiResult<Extend> {
    use vendors::tuya::{ElectricalMeasurements, OnOffOptions};
    let electrical_measurements = match args.get("electrical_measurements") {
        None => None,
        Some(v) if v.as_bool() == Ok(false) => None,
        Some(v) if v.as_bool() == Ok(true) => Some(ElectricalMeasurements::Standard),
        Some(v) if v.to_string() == "ts011f" => Some(ElectricalMeasurements::Ts011f),
        Some(v) => {
            return err(format!(
                "tuya::on_off: electrical_measurements must be a bool or \"ts011f\", got {v}"
            ));
        }
    };
    Ok(vendors::tuya::on_off(&OnOffOptions {
        endpoints: args.get("endpoints").map(strings),
        on_off_countdown: feature(args, "on_off_countdown")?,
        power_outage_memory: feature(args, "power_outage_memory")?,
        power_on_behavior2: feature(args, "power_on_behavior2")?,
        power_on_behavior: flag(args, "power_on_behavior", true),
        switch_type: feature(args, "switch_type")?,
        switch_type_button: feature(args, "switch_type_button")?,
        backlight_mode_off_on: feature(args, "backlight_mode_off_on")?,
        backlight_mode_off_normal_inverted: flag(args, "backlight_mode_off_normal_inverted", false),
        indicator_mode: feature(args, "indicator_mode")?,
        electrical_measurements,
        child_lock: feature(args, "child_lock")?,
        inching_switch: feature(args, "inching_switch")?,
        power_on_behavior3: flag(args, "power_on_behavior3", false),
        switch_type_curtain: flag(args, "switch_type_curtain", false),
        backlight_mode_low_medium_high: flag(args, "backlight_mode_low_medium_high", false),
        indicator_mode_none_relay_pos: flag(args, "indicator_mode_none_relay_pos", false),
        switch_mode: flag(args, "switch_mode", false),
    }))
}

/// `tuya.modernExtend.tuyaLight()`: defaults no power on behavior, color temperature without
/// startup, color with the red fix, do not disturb and color power on behavior.
fn tuya_light(args: Map) -> RhaiResult<Extend> {
    let min_brightness = match args
        .get("min_brightness")
        .map(ToString::to_string)
        .as_deref()
    {
        None | Some("none") => vendors::tuya::MinBrightness::None,
        Some("attribute") => vendors::tuya::MinBrightness::Attribute,
        Some("command") => vendors::tuya::MinBrightness::Command,
        Some(other) => return Err(format!("unknown min_brightness '{other}'").into()),
    };
    Ok(vendors::tuya::tuya_light(&vendors::tuya::TuyaLightArgs {
        light: light_args(&args, false, true)?,
        do_not_disturb: flag(&args, "do_not_disturb", true),
        color_power_on_behavior: flag(&args, "color_power_on_behavior", true),
        power_on_behavior: flag(&args, "power_on_behavior", false),
        switch_type: flag(&args, "switch_type", false),
        min_brightness,
    }))
}

/// `#{ day, transitions, scale, min_temperature, max_temperature }` of
/// `thermostatScheduleDayMultiDPWithDayNumber(day, transitions, {scale, minTemperature,
/// maxTemperature})`, herdsman's defaults for those not given.
fn schedule_day_options(options: &Map) -> RhaiResult<(u8, usize, vendors::tuya::ScheduleRange)> {
    let int = |k: &str, d: i64| options.get(k).and_then(|x| x.as_int().ok()).unwrap_or(d);
    let float = |k: &str, d: f64| {
        options
            .get(k)
            .and_then(|x| to_json(x).as_f64())
            .unwrap_or(d)
    };
    let default = vendors::tuya::ScheduleRange::default();
    Ok((
        u8::try_from(int("day", 0)).map_err(|_| "schedule_day must be 0..255")?,
        usize::try_from(int("transitions", 4)).map_err(|_| "transitions must be positive")?,
        vendors::tuya::ScheduleRange {
            scale: float("scale", default.scale),
            min: float("min_temperature", default.min),
            max: float("max_temperature", default.max),
        },
    ))
}

fn schedule_day_to(v: &Dynamic, options: &Map) -> RhaiResult<rhai::Blob> {
    let (day, transitions, range) = schedule_day_options(options)?;
    let mut data =
        vendors::tuya::schedule_to(&protocol::js::string(&to_json(v)), transitions, range)
            .map_err(|e| e.to_string())?;
    data[0] = day;
    Ok(data)
}
