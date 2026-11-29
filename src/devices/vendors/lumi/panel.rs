//! `lumi_smart_panel_ZNCJMB14LM`: the display settings of the Aqara smart touch panel S1.

use std::sync::Arc;

use anyhow::{Result, anyhow, bail};
use serde_json::{Value as Json, json};

use super::settings::lumi_write;
use super::switch::lookup_name;
use crate::devices::converters::fz;
use crate::devices::{FromZigbee, Payload, REPORT, SetImpl, SetResult, ToZigbee};

/// `(state key, attribute, lookup)`; `None` lookups are written / published as they are.
type Setting = (&'static str, u16, Option<&'static [(&'static str, i64)]>);

const THEME: &[(&str, i64)] = &[("classic", 0), ("concise", 1)];
const SAVER_STYLE: &[(&str, i64)] = &[("classic", 1), ("analog clock", 2)];
const BEEP: &[(&str, i64)] = &[("mute", 0), ("low", 1), ("medium", 2), ("high", 3)];
const SWITCHES: &[(&str, i64)] = &[
    ("none", 0),
    ("1", 1),
    ("2", 2),
    ("1 and 2", 3),
    ("3", 4),
    ("1 and 3", 5),
    ("2 and 3", 6),
    ("all", 7),
];
const FONT: &[(&str, i64)] = &[("small", 3), ("medium", 4), ("large", 5)];
const HOMEPAGE: &[(&str, i64)] = &[("scene", 0), ("feel", 1), ("thermostat", 2), ("switch", 3)];
const LANGUAGE: &[(&str, i64)] = &[("chinese", 0), ("english", 1)];

const ENUMS: &[Setting] = &[
    ("theme", 0x0215, Some(THEME)),
    ("screen_saver_style", 0x0214, Some(SAVER_STYLE)),
    ("beep_volume", 0x0212, Some(BEEP)),
    ("available_switches", 0x022b, Some(SWITCHES)),
    ("font_size", 0x0217, Some(FONT)),
    ("homepage", 0x0219, Some(HOMEPAGE)),
    ("language", 0x0210, Some(LANGUAGE)),
];

fn name_of(v: &Json, table: &[(&'static str, i64)]) -> Option<&'static str> {
    let v = v.as_i64()?;
    table.iter().find(|(_, c)| *c == v).map(|(n, _)| *n)
}

/// `!!(value & 1)`
fn bit0(v: &Json) -> bool {
    v.as_i64().is_some_and(|v| v & 1 != 0)
}

/// The fromZigbee converter: settings in herdsman's order, unknown codes left out.
pub fn fz_smart_panel() -> FromZigbee {
    fz(
        "manuSpecificLumi",
        REPORT,
        vec![],
        Arc::new(|msg, _| {
            let d = &msg.data;
            let get = |attr: u16| d.get(&attr.to_string());
            let mut p = Payload::new();
            let enum_key = |p: &mut Payload, key: &str, attr: u16| {
                let (_, _, table) = ENUMS.iter().find(|(k, ..)| *k == key).expect("known");
                if let Some(n) = get(attr).and_then(|v| name_of(v, table.unwrap_or_default())) {
                    p.insert(key.into(), json!(n));
                }
            };
            enum_key(&mut p, "theme", 0x0215);
            enum_key(&mut p, "screen_saver_style", 0x0214);
            if let Some(v) = get(0x0213) {
                p.insert("standby_enabled".into(), json!(bit0(v)));
            }
            enum_key(&mut p, "beep_volume", 0x0212);
            if let Some(v) = get(0x0211) {
                p.insert("lcd_brightness".into(), v.clone());
            }
            enum_key(&mut p, "available_switches", 0x022b);
            enum_key(&mut p, "font_size", 0x0217);
            enum_key(&mut p, "homepage", 0x0219);
            enum_key(&mut p, "language", 0x0210);
            if let Some(v) = get(0x0216) {
                p.insert("standby_time".into(), v.clone());
            }
            if let Some(v) = get(0x0218) {
                p.insert("lcd_auto_brightness_enabled".into(), json!(bit0(v)));
            }
            if let Some(v) = get(0x0221) {
                p.insert(
                    "screen_saver_enabled".into(),
                    json!(crate::util::js_truthy(v)),
                );
            }
            if let Some(v) = get(0x0222) {
                p.insert("standby_lcd_brightness".into(), v.clone());
            }
            for (n, attr) in [(1, 0x0223), (2, 0x0224), (3, 0x0225)] {
                let Some(bytes) = get(attr).and_then(Json::as_array) else {
                    continue;
                };
                let icon = bytes
                    .first()
                    .and_then(Json::as_i64)
                    .filter(|i| (1..=11).contains(i));
                if let Some(i) = icon {
                    p.insert(format!("switch_{n}_icon"), json!(i.to_string()));
                }
                // String.fromCharCode of the remaining bytes
                let text: String = bytes
                    .iter()
                    .skip(1)
                    .filter_map(|b| {
                        b.as_u64()
                            .and_then(|b| u32::try_from(b).ok())
                            .and_then(char::from_u32)
                    })
                    .collect();
                p.insert(format!("switch_{n}_text"), json!(text));
            }
            Some(p)
        }),
    )
}

const PLAIN: &[(&str, u16, u8)] = &[
    ("standby_enabled", 531, 0x10),
    ("lcd_brightness", 529, 0x20),
    ("standby_time", 534, 0x23),
    ("lcd_auto_brightness_enabled", 536, 0x10),
    ("screen_saver_enabled", 545, 0x10),
    ("standby_lcd_brightness", 546, 0x20),
];
/// `(state key, attribute, lookup)` of the enum settings written.
type EnumWrite = (&'static str, u16, &'static [(&'static str, i64)]);
const ENUM_WRITES: &[EnumWrite] = &[
    ("theme", 533, THEME),
    ("beep_volume", 530, BEEP),
    ("language", 528, LANGUAGE),
    ("screen_saver_style", 532, SAVER_STYLE),
    ("font_size", 535, FONT),
    ("homepage", 537, HOMEPAGE),
    ("available_switches", 555, SWITCHES),
];

/// `switch_N_text_icon`: icon byte then the text's UTF-16 code units (as bytes).
fn text_icon(n: u16, value: &Json) -> Result<SetResult> {
    if !value.is_object() {
        bail!("Value is not an object, got {value}");
    }
    let icon_key = format!("switch_{n}_icon");
    let text_key = format!("switch_{n}_text");
    let icons: Vec<(String, i64)> = (1..=11).map(|i| (i.to_string(), i)).collect();
    let icons: Vec<(&str, i64)> = icons.iter().map(|(s, i)| (s.as_str(), *i)).collect();
    let mut state = Payload::new();
    let mut payload = vec![];
    match value.get(&icon_key).filter(|v| !v.is_null()) {
        Some(icon) => {
            payload.push(json!(lookup_name(icon, &icons)?));
            state.insert(icon_key, icon.clone());
        }
        None => {
            payload.push(json!(1));
            state.insert(icon_key, json!("1"));
        }
    }
    let text = value
        .get(&text_key)
        .filter(|v| !v.is_null())
        // `"".text.split(..)` throws in herdsman
        .ok_or_else(|| anyhow!("Cannot read properties of undefined (reading 'split')"))?;
    let s = text
        .as_str()
        .map_or_else(|| text.to_string(), str::to_string);
    payload.extend(s.encode_utf16().map(|u| json!(u & 0xff)));
    state.insert(text_key, text.clone());
    Ok(SetResult {
        actions: vec![lumi_write(546 + n, 0x41, Json::Array(payload))],
        state,
    })
}

/// The toZigbee converter (set only).
pub fn tz_smart_panel() -> ToZigbee {
    let mut keys: Vec<String> = [
        "theme",
        "standby_enabled",
        "beep_volume",
        "lcd_brightness",
        "language",
        "screen_saver_style",
        "standby_time",
        "font_size",
        "lcd_auto_brightness_enabled",
        "homepage",
        "screen_saver_enabled",
        "standby_lcd_brightness",
        "available_switches",
    ]
    .map(String::from)
    .to_vec();
    keys.extend((1..=3).map(|n| format!("switch_{n}_text_icon")));
    ToZigbee {
        keys,
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            if let Some((_, attr, table)) = ENUM_WRITES.iter().find(|(k, ..)| *k == key) {
                let code = lookup_name(value, table)?;
                return Ok(SetResult {
                    actions: vec![lumi_write(*attr, 0x20, json!(code))],
                    state: Payload::from_iter([(key.to_string(), value.clone())]),
                });
            }
            if let Some((_, attr, data_type)) = PLAIN.iter().find(|(k, ..)| *k == key) {
                return Ok(SetResult {
                    actions: vec![lumi_write(*attr, *data_type, value.clone())],
                    state: Payload::from_iter([(key.to_string(), value.clone())]),
                });
            }
            match key {
                "switch_1_text_icon" => text_icon(1, value),
                "switch_2_text_icon" => text_icon(2, value),
                "switch_3_text_icon" => text_icon(3, value),
                _ => bail!("Not supported: '{key}'"),
            }
        }))),
        ..Default::default()
    }
}
