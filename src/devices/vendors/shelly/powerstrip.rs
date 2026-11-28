//! Power strip specific RPC settings (UI / LED, power on behavior per socket).

use std::sync::Arc;

use serde_json::{Map, Value as Json, json};

use crate::devices::exposes::{Expose, access};
use crate::devices::vendors::shelly::inputs::{WRITE_ONLY, require_rpc_endpoint};
use crate::devices::vendors::shelly::rpc::{
    defined, object, or_zero, percentage, rpc_send, tz_rpc, validate_time,
};
use crate::devices::{Payload, SetImpl, SetResult, ToZigbee};

/// The `PowerstripUI` feature: LED rings and socket buttons, written over RPC.
pub(crate) fn powerstrip_ui(exposes: &mut Vec<Expose>, to_zigbee: &mut Vec<ToZigbee>) {
    exposes.push(
        Expose::enumeration(
            "led_mode",
            access::STATE_SET,
            vec![json!("off"), json!("switch"), json!("power")],
        )
        .with_label("LED Mode")
        .with_description(&format!(
            "Controls the behaviour of the LED rings around the sockets. {WRITE_ONLY}"
        ))
        .with_category("config"),
    );
    let mut colors = Expose::composite("led_colors", "led_colors", access::STATE_SET);
    for (name, label) in [
        ("on_r", "Red (on)"),
        ("on_g", "Green (on)"),
        ("on_b", "Blue (on)"),
        ("on_brightness", "Brightness (on)"),
        ("off_r", "Red (off)"),
        ("off_g", "Green (off)"),
        ("off_b", "Blue (off)"),
        ("off_brightness", "Brightness (off)"),
    ] {
        colors = colors.with_feature(percentage(name, label));
    }
    exposes.push(
        colors
            .with_label("LED colors in 'switch' mode")
            .with_description(&format!(
                "Colors of the LED rings while the LED mode is 'switch'. {WRITE_ONLY}"
            ))
            .with_category("config"),
    );
    exposes.push(
        percentage("led_power_brightness", "LED brightness in 'power' mode")
            .with_description(&format!(
                "Brightness of the LED rings while the LED mode is 'power'. {WRITE_ONLY}"
            ))
            .with_category("config"),
    );
    exposes.push(
        Expose::composite("led_night_mode", "led_night_mode", access::STATE_SET)
            .with_feature(Expose::binary(
                "enable",
                access::STATE_SET,
                json!(true),
                json!(false),
            ))
            .with_feature(percentage("brightness", "Brightness"))
            .with_feature(
                Expose::text("from", access::STATE_SET)
                    .with_label("Active from")
                    .with_description("hh:mm"),
            )
            .with_feature(
                Expose::text("until", access::STATE_SET)
                    .with_label("Active until")
                    .with_description("hh:mm"),
            )
            .with_label("LED night mode")
            .with_description(&format!(
                "Adjust LED brightness during night time. {WRITE_ONLY}"
            ))
            .with_category("config"),
    );
    let mut buttons = Expose::composite("buttons_enabled", "buttons_enabled", access::STATE_SET);
    for id in 0..4 {
        buttons = buttons.with_feature(
            Expose::binary(
                &format!("switch_{id}"),
                access::STATE_SET,
                json!("momentary"),
                json!("detached"),
            )
            .with_label(&format!("Endpoint: {}", id + 1)),
        );
    }
    exposes.push(
        buttons
            .with_label("Buttons enabled")
            .with_description(&format!(
                "Whether each socket button switches its own socket or is detached. {WRITE_ONLY}"
            ))
            .with_category("config"),
    );
    to_zigbee.push(tz_rpc("led_mode", |v| {
        Ok(json!({"config": {"leds": {"mode": v}}}))
    }));
    to_zigbee.push(tz_rpc("led_colors", |v| {
        let v = object(v)?;
        let rgb = |p: &str| {
            json!([
                or_zero(v, &format!("{p}_r")),
                or_zero(v, &format!("{p}_g")),
                or_zero(v, &format!("{p}_b"))
            ])
        };
        Ok(json!({"config": {"leds": {"colors": {"switch:0": {
            "on": {"rgb": rgb("on"), "brightness": or_zero(v, "on_brightness")},
            "off": {"rgb": rgb("off"), "brightness": or_zero(v, "off_brightness")},
        }}}}}))
    }));
    to_zigbee.push(tz_rpc("led_power_brightness", |v| {
        let brightness = if v.is_null() { json!(0) } else { v.clone() };
        Ok(json!({"config": {"leds": {"colors": {"power": {"brightness": brightness}}}}}))
    }));
    to_zigbee.push(tz_rpc("led_night_mode", |v| {
        let v = object(v)?;
        validate_time(v.get("from"))?;
        validate_time(v.get("until"))?;
        let night = defined(&[
            ("enable", v.get("enable")),
            ("brightness", v.get("brightness")),
            ("active_between", Some(&json!([v["from"], v["until"]]))),
        ]);
        Ok(json!({"config": {"leds": {"night_mode": night}}}))
    }));
    to_zigbee.push(tz_rpc("buttons_enabled", |v| {
        let v = object(v)?;
        let mut controls = Map::new();
        for id in 0..4 {
            controls.insert(
                format!("switch:{id}"),
                defined(&[("in_mode", v.get(&format!("switch_{id}")))]),
            );
        }
        Ok(json!({"config": {"controls": controls}}))
    }));
}

/// The `PowerstripPowerOnBehavior` feature: `power_on_behavior` per socket over RPC.
pub(crate) fn powerstrip_power_on_behavior(
    exposes: &mut Vec<Expose>,
    to_zigbee: &mut Vec<ToZigbee>,
) {
    for channel in 1..=4 {
        exposes.push(
            Expose::enumeration(
                "power_on_behavior",
                access::STATE_SET,
                ["off", "on", "previous", "match_input"]
                    .iter()
                    .map(|v| json!(v))
                    .collect(),
            )
            .with_description(
                "Behavior of the socket after a power outage. 'previous' restores the last known state.",
            )
            .with_category("config")
            .with_endpoint(&channel.to_string()),
        );
    }
    to_zigbee.push(ToZigbee {
        keys: vec!["power_on_behavior".into()],
        set: Some(SetImpl::Native(Arc::new(|key, value, meta| {
            let Some(v) = value.as_str() else {
                anyhow::bail!("'{key}' is not a string, got '{value}'");
            };
            let Some(name) = meta.endpoint_name else {
                anyhow::bail!("'endpoint_name' is not a string, got 'undefined'");
            };
            require_rpc_endpoint(meta)?;
            let id = name
                .parse::<f64>()
                .map_or(Json::Null, |n| crate::devices::number_json(n - 1.0));
            let initial = if v == "previous" { "restore_last" } else { v };
            Ok(SetResult {
                actions: rpc_send(
                    "Switch.SetConfig",
                    &json!({"id": id, "config": {"initial_state": initial}}),
                ),
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        }))),
        ..Default::default()
    });
}
