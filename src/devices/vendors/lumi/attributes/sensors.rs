//! Sensor keys of `numericAttributes2Payload`: states, measurements, gas / smoke, presence.

use anyhow::Result;
use serde_json::{Value as Json, json};

use super::{Cx, key_247, names, on_off, one, sensitivity};
use crate::devices::utils::{assert_number, get_from_lookup};
use crate::devices::{Fields, Payload, PayloadExt, number_json, precision_round};
use protocol::js;

pub(super) fn key_100(cx: &Cx, v: &Json, p: &mut Payload) -> Result<()> {
    let mut set = |k: &str, value: Json| {
        p.insert(k.into(), value);
    };
    if cx.is(&[
        "QBKG18LM",
        "QBKG20LM",
        "QBKG31LM",
        "QBKG39LM",
        "QBKG41LM",
        "QBCZ15LM",
        "LLKZMK11LM",
        "QBKG12LM",
        "QBKG03LM",
        "QBKG25LM",
    ]) {
        let mapping = match cx.model {
            "QBCZ15LM" => "relay",
            "LLKZMK11LM" => "l1",
            _ => "left",
        };
        set(&format!("state_{mapping}"), on_off(v));
    } else if cx.is(&["WXKG14LM", "WXKG16LM", "WXKG17LM"]) {
        set(
            "click_mode",
            get_from_lookup(v, &names(&[(1, "fast"), (2, "multi")]))?.clone(),
        );
    } else if cx.is(&[
        "WXCJKG11LM",
        "WXCJKG12LM",
        "WXCJKG13LM",
        "ZNMS12LM",
        "ZNCLBL01LM",
        "RTCGQ12LM",
        "RTCGQ13LM",
        "RTCGQ14LM",
        "ZNJLBL01LM",
        "PS-S04D",
        "RTCGQ11LM",
        "SJCGQ11LM",
    ]) {
        // unknown or unreliable on these (zigbee2mqtt#11126, #12279, #33001, #12018); RTCGQ11LM
        // occupancy comes from a timer; PS-S04D presence from 0x0142
    } else if cx.is(&["RTCGQ15LM"]) {
        set("occupancy", v.clone());
    } else if cx.is(&["WSDCGQ01LM", "WSDCGQ11LM", "WSDCGQ12LM", "VOCKQJK11LM"]) {
        // non-realistic values are filtered (zigbee2mqtt#798)
        let t = js::parse_float(v) / 100.0;
        if t > -65.0 && t < 65.0 {
            set("temperature", number_json(t));
        }
    } else if cx.is(&["MCCGQ11LM", "MCCGQ14LM"]) {
        set("contact", json!(v.as_f64() == Some(0.0)));
    } else if cx.is(&["SJCGQ13LM"]) {
        set("water_leak", json!(one(v)));
    } else if cx.is(&["JTYJ-GD-01LM/BW"]) {
        set("smoke_density", v.clone());
    } else if cx.is(&["GZCGQ01LM"]) {
        if let Some(n) = v.as_f64() {
            set("illuminance", number_json(n));
        }
    } else {
        set("state", on_off(v));
    }
    Ok(())
}

pub(super) fn state_keys(cx: &Cx, k: u32, v: &Json, p: &mut Payload) -> Result<()> {
    match k {
        101 => key_101(cx, v, p)?,
        102 => key_102(cx, v, p)?,
        103 if cx.is(&["RTCZCGQ11LM"]) => {
            let m = get_from_lookup(v, &names(&[(0, "undirected"), (1, "left_right")]))?.clone();
            p.set("monitoring_mode", m);
        }
        105 if cx.is(&["RTCGQ13LM"]) => {
            p.set(
                "motion_sensitivity",
                get_from_lookup(v, &sensitivity())?.clone(),
            );
        }
        105 if cx.is(&["RTCZCGQ11LM"]) => {
            let d = get_from_lookup(v, &names(&[(0, "far"), (1, "medium"), (2, "near")]))?.clone();
            p.set("approach_distance", d);
        }
        105 if cx.is(&["RTCGQ14LM"]) => {
            p.set("detection_interval", v.clone());
        }
        106 if cx.is(&["RTCGQ14LM"]) => {
            p.set(
                "motion_sensitivity",
                get_from_lookup(v, &sensitivity())?.clone(),
            );
        }
        107 if cx.is(&["RTCGQ14LM"]) => {
            p.set("trigger_indicator", json!(one(v)));
        }
        _ => {}
    }
    Ok(())
}

fn key_101(cx: &Cx, v: &Json, p: &mut Payload) -> Result<()> {
    if cx.is(&[
        "QBKG18LM",
        "QBKG20LM",
        "QBKG31LM",
        "QBKG39LM",
        "QBKG41LM",
        "QBCZ15LM",
        "QBKG25LM",
        "QBKG33LM",
        "QBKG34LM",
        "LLKZMK11LM",
        "QBKG12LM",
        "QBKG03LM",
    ]) {
        let mapping = match cx.model {
            "QBCZ15LM" => "usb",
            "QBKG25LM" | "QBKG33LM" | "QBKG34LM" => "center",
            "LLKZMK11LM" => "l2",
            _ => "right",
        };
        p.insert(format!("state_{mapping}"), on_off(v));
    } else if cx.is(&["RTCGQ12LM", "RTCGQ14LM", "RTCGQ15LM"]) {
        // high values in the dark (zigbee2mqtt#12596)
        let n = assert_number(v, None)?;
        p.set(
            "illuminance",
            number_json(if n > 65000.0 { 0.0 } else { n }),
        );
    } else if cx.is(&["WSDCGQ01LM", "WSDCGQ11LM", "WSDCGQ12LM", "VOCKQJK11LM"]) {
        let h = js::parse_float(v) / 100.0;
        if (0.0..=100.0).contains(&h) {
            p.set("humidity", number_json(h));
        }
    } else if cx.is(&["ZNJLBL01LM", "ZNCLDJ12LM"]) {
        p.set("battery", v.clone());
    } else if cx.is(&["ZNCLBL01LM"]) {
        p.set(
            "battery",
            number_json(precision_round(assert_number(v, None)? / 2.0, 2)),
        );
    } else if cx.is(&["RTCZCGQ11LM"]) {
        let presence =
            get_from_lookup(v, &[(0, json!(false)), (1, json!(true)), (255, Json::Null)])?.clone();
        p.set("presence", presence);
    } else if cx.is(&["ZNXDD01LM"]) {
        p.set("brightness", v.clone());
    }
    Ok(())
}

fn presence_events(with_null: bool) -> Vec<(i64, Json)> {
    let mut t = names(&[
        (0, "enter"),
        (1, "leave"),
        (2, "left_enter"),
        (3, "right_leave"),
        (4, "right_enter"),
        (5, "left_leave"),
        (6, "approach"),
        (7, "away"),
    ]);
    if with_null {
        t.push((255, Json::Null));
    }
    t
}

fn key_102(cx: &Cx, v: &Json, p: &mut Payload) -> Result<()> {
    if cx.is(&["QBKG25LM", "QBKG33LM", "QBKG34LM"]) {
        p.set("state_right", on_off(v));
    } else if cx.is(&["TH-S04D"]) {
        p.set("battery", v.clone());
    } else if cx.is(&["WSDCGQ01LM", "WSDCGQ11LM"]) {
        p.set("pressure", number_json(assert_number(v, None)? / 100.0));
    } else if cx.is(&["RTCZCGQ11LM"]) {
        // `meta.device.applicationVersion < 50`: false for an unknown version
        if cx.meta.device.app_version.is_some_and(|a| a < 50) {
            p.set(
                "presence_event",
                get_from_lookup(v, &presence_events(true))?.clone(),
            );
        } else {
            p.set(
                "motion_sensitivity",
                get_from_lookup(v, &sensitivity())?.clone(),
            );
        }
    } else if cx.is(&["ZNXDD01LM"]) {
        p.set("color_temp", v.clone());
    }
    // WSDCGQ12LM: less accurate than msPressureMeasurement's scaledValue, ignored
    Ok(())
}

fn smoke_density_dbm() -> Vec<(i64, Json)> {
    [
        0.0, 0.085, 0.088, 0.093, 0.095, 0.1, 0.105, 0.11, 0.115, 0.12, 0.125,
    ]
    .iter()
    .zip(0i64..)
    .map(|(v, k)| (k, number_json(*v)))
    .collect()
}

fn gas_or_smoke(cx: &Cx, v: &Json, p: &mut Payload) {
    if cx.is(&["JT-BZ-01AQ/A"]) {
        p.set("gas", json!(one(v)));
    } else if cx.is(&["JY-GZ-01AQ"]) {
        p.set("smoke", json!(one(v)));
    }
}

fn density(cx: &Cx, v: &Json, p: &mut Payload) -> Result<()> {
    if cx.is(&["JT-BZ-01AQ/A"]) {
        p.set("gas_density", v.clone());
    } else if cx.is(&["JY-GZ-01AQ"]) {
        p.set("smoke_density", v.clone());
        p.set(
            "smoke_density_dbm",
            get_from_lookup(v, &smoke_density_dbm())?.clone(),
        );
    }
    Ok(())
}

const GAS_SMOKE: [&str; 2] = ["JT-BZ-01AQ/A", "JY-GZ-01AQ"];

pub(super) fn power_keys(cx: &Cx, k: u32, v: &Json, p: &mut Payload) -> Result<()> {
    match k {
        149 => {
            let mut energy = assert_number(v, None)?;
            if cx.is(&["LLKZMK12LM"]) {
                energy /= 1000.0;
            }
            p.set("energy", number_json(energy));
            // consumption is deprecated
            p.set("consumption", number_json(energy));
        }
        150 if cx.is(&["KD-R01D", "WS-K05E"]) => {
            p.set("voltage", number_json(assert_number(v, None)? * 0.01));
        }
        150 if !cx.is(&["JTYJ-GD-01LM/BW"]) => {
            p.set("voltage", number_json(assert_number(v, None)? * 0.1));
        }
        151 => {
            let n = assert_number(v, None)?;
            let current = if cx.is(&["LLKZMK11LM"]) { n } else { n * 0.001 };
            p.set("current", number_json(current));
        }
        // DJT11LM: constant values of unknown meaning
        152 if !cx.is(&["DJT11LM"]) => {
            p.set("power", number_json(assert_number(v, None)?));
        }
        159 if cx.is(&["JT-BZ-01AQ/A"]) => {
            let s = get_from_lookup(v, &names(&[(1, "15%LEL"), (2, "10%LEL")]))?.clone();
            p.set("gas_sensitivity", s);
        }
        159 if cx.is(&["MCCGQ13LM"]) => {
            // getKey(p1DetectionDistanceLookup, value): the name of the value, or undefined
            let d = names(&[(1, "10mm"), (2, "20mm"), (3, "30mm")])
                .into_iter()
                .find(|(k, _)| v.as_i64() == Some(*k))
                .map(|(_, n)| n);
            if let Some(d) = d {
                p.set("detection_distance", d);
            }
        }
        160 => gas_or_smoke(cx, v, p),
        161 => density(cx, v, p)?,
        162 if cx.is(&GAS_SMOKE) => {
            p.set("test", json!(one(v)));
        }
        163 if cx.is(&GAS_SMOKE) => {
            p.set("buzzer_manual_mute", json!(one(v)));
        }
        164 if cx.is(&["JT-BZ-01AQ/A"]) => {
            let s = get_from_lookup(v, &names(&[(0, "work"), (1, "preparation")]))?.clone();
            p.set("state", s);
        }
        164 if cx.is(&["JY-GZ-01AQ"]) => {
            p.set("heartbeat_indicator", json!(one(v)));
        }
        165 if cx.is(&["JY-GZ-01AQ"]) => {
            p.set("linkage_alarm", json!(one(v)));
        }
        166 if cx.is(&["JT-BZ-01AQ/A"]) => {
            p.set("linkage_alarm", json!(one(v)));
        }
        _ => {}
    }
    Ok(())
}

pub(super) fn config_keys(cx: &Cx, k: u32, v: &Json, p: &mut Payload) -> Result<()> {
    match k {
        240 => {
            p.set("flip_indicator_light", on_off(v));
        }
        247 => key_247(cx, v, p)?,
        258 => {
            p.set("detection_interval", v.clone());
        }
        268 if cx.is(&["RTCGQ13LM", "RTCGQ14LM", "RTCZCGQ11LM", "PS-S04D"]) => {
            p.set(
                "motion_sensitivity",
                get_from_lookup(v, &sensitivity())?.clone(),
            );
        }
        268 if cx.is(&["JT-BZ-01AQ/A"]) => {
            let s = get_from_lookup(v, &names(&[(1, "15%LEL"), (2, "10%LEL")]))?.clone();
            p.set("gas_sensitivity", s);
        }
        293 => {
            let m = get_from_lookup(v, &names(&[(1, "fast"), (2, "multi")]))?.clone();
            p.set("click_mode", m);
        }
        294 if cx.is(&GAS_SMOKE) => {
            p.set("buzzer_manual_mute", json!(one(v)));
        }
        295 if cx.is(&GAS_SMOKE) => {
            p.set("test", json!(one(v)));
        }
        313 if cx.is(&["JT-BZ-01AQ/A"]) => {
            let s = get_from_lookup(v, &names(&[(0, "work"), (1, "preparation")]))?.clone();
            p.set("state", s);
        }
        314 => gas_or_smoke(cx, v, p),
        315 => density(cx, v, p)?,
        316 if cx.is(&["JY-GZ-01AQ"]) => {
            p.set("heartbeat_indicator", json!(one(v)));
        }
        317 if cx.is(&GAS_SMOKE) => {
            p.set("buzzer_manual_alarm", json!(one(v)));
        }
        320 if cx.is(&["MCCGQ13LM"]) => {
            let t = get_from_lookup(v, &[(0, json!(false)), (1, json!(true))])?.clone();
            p.set("tamper", t);
        }
        _ => presence_keys(cx, k, v, p)?,
    }
    Ok(())
}

fn presence_keys(cx: &Cx, k: u32, v: &Json, p: &mut Payload) -> Result<()> {
    match k {
        322 if cx.is(&["RTCZCGQ11LM", "PS-S04D"]) => {
            let presence =
                get_from_lookup(v, &[(0, json!(false)), (1, json!(true)), (255, Json::Null)])?
                    .clone();
            p.set("presence", presence);
        }
        323 if cx.is(&["RTCZCGQ11LM"]) => {
            p.set(
                "presence_event",
                get_from_lookup(v, &presence_events(false))?.clone(),
            );
        }
        324 if cx.is(&["RTCZCGQ11LM"]) => {
            let m = get_from_lookup(v, &names(&[(0, "undirected"), (1, "left_right")]))?.clone();
            p.set("monitoring_mode", m);
        }
        326 if cx.is(&["RTCZCGQ11LM"]) => {
            let d = get_from_lookup(v, &names(&[(0, "far"), (1, "medium"), (2, "near")]))?.clone();
            p.set("approach_distance", d);
        }
        // hard switch of the operation mode, from `msg.data` rather than the struct value
        328 if cx.is(&["CTP-R01"]) => {
            let raw = cx.msg.data.get("328").unwrap_or(&Json::Null);
            let m = get_from_lookup(raw, &names(&[(0, "action_mode"), (1, "scene_mode")]))?.clone();
            p.set("operation_mode", m);
        }
        329 if cx.is(&["CTP-R01"]) => {
            p.set("action", "side_up");
            let side = cx.msg.data.get_f64("329");
            p.set("side", side.map_or(Json::Null, |s| number_json(s + 1.0)));
        }
        331 if cx.is(&GAS_SMOKE) => {
            p.set("linkage_alarm", json!(one(v)));
        }
        332 if cx.is(&GAS_SMOKE) => {
            p.set("linkage_alarm_state", json!(one(v)));
        }
        338 if cx.is(&["RTCGQ14LM"]) => {
            p.set("trigger_indicator", json!(one(v)));
        }
        _ => {}
    }
    Ok(())
}
