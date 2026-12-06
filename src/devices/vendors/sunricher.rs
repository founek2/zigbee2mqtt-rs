//! Sunricher (herdsman-converters `lib/sunricher.ts`): manufacturer specific genBasic settings.

use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::devices::converters::fz;
use crate::devices::exposes::{Expose, access};
use crate::devices::number::number_json;
use crate::devices::utils::{assert_string, not_a_number};
use crate::devices::{
    Action, Extend, GetImpl, Payload, REPORT, SetImpl, SetResult, ToZigbee, ZclAction,
};
use crate::js;
use crate::protocol::zcl::dt;

/// `sunricherManufacturerCode`
pub const MANUFACTURER_CODE: u16 = 0x1224;

/// A uint8 genBasic attribute of Sunricher's: its read (the `get` and, failures ignored, the
/// `configure` of herdsman's extends) and write.
#[derive(Clone, Copy)]
struct Setting(u16);

impl Setting {
    fn read(self) -> Action {
        Action::Zcl(
            ZclAction::read("genBasic", [self.0.to_string()])
                .endpoint(1)
                .manufacturer(MANUFACTURER_CODE),
        )
    }

    fn write_action(self, value: f64) -> Action {
        Action::Zcl(
            ZclAction::write(
                "genBasic",
                vec![(self.0.to_string(), Some(dt::UINT8), json!(value))],
            )
            .manufacturer(MANUFACTURER_CODE),
        )
    }

    /// The received value (`msg.data[attribute]`).
    fn received(self, data: &Payload) -> Option<&Json> {
        data.get(&self.0.to_string())
    }

    /// The extend: converters for `key`, the expose, and the read in `configure`.
    fn extend(self, expose: Expose, fz_convert: crate::devices::NativeFz, set: SetImpl) -> Extend {
        let key = expose.name.clone().unwrap_or_default();
        Extend {
            exposes: vec![expose],
            from_zigbee: vec![fz("genBasic", REPORT, vec![], fz_convert)],
            to_zigbee: vec![ToZigbee {
                keys: vec![key],
                set: Some(set),
                get: Some(GetImpl::Native(Arc::new(move |_, _| {
                    Ok(vec![Action::Zcl(
                        ZclAction::read("genBasic", [self.0.to_string()])
                            .manufacturer(MANUFACTURER_CODE),
                    )])
                }))),
                ..Default::default()
            }],
            configure: vec![Action::Optional(Box::new(self.read()))],
            ..Default::default()
        }
    }
}

const SWITCH_TYPES: [(&str, u8); 3] = [("push_button", 0), ("normal_on_off", 1), ("three_way", 2)];

/// `sunricher.extend.externalSwitchType()`: genBasic `0x8803`, published by name
/// (`"unknown"` for other values) and as a number.
pub fn external_switch_type() -> Extend {
    let setting = Setting(0x8803);
    let values = SWITCH_TYPES.iter().map(|(name, _)| json!(name)).collect();
    let expose = Expose::enumeration("external_switch_type", access::ALL, values)
        .with_label("External switch type");
    let convert: crate::devices::NativeFz = Arc::new(move |msg, _| {
        let value = setting.received(&msg.data)?;
        let name = value
            .as_u64()
            .and_then(|v| SWITCH_TYPES.iter().find(|(_, id)| u64::from(*id) == v))
            .map_or("unknown", |(name, _)| name);
        Some(Payload::from_iter([
            ("external_switch_type".to_string(), json!(name)),
            ("external_switch_type_numeric".to_string(), value.clone()),
        ]))
    });
    let set = SetImpl::Native(Arc::new(move |key, value, _| {
        let name = assert_string(value, None)?;
        // `value_lookup[value] ?? Number.parseInt(value, 10)`; Node's Buffer writes NaN as 0
        let numeric = SWITCH_TYPES
            .iter()
            .find(|(n, _)| *n == name)
            .map_or_else(|| js::parse_int(value), |(_, id)| f64::from(*id));
        let numeric = if numeric.is_nan() { 0.0 } else { numeric };
        Ok(SetResult {
            actions: vec![setting.write_action(numeric)],
            state: Payload::from_iter([(key.to_string(), value.clone())]),
        })
    }));
    setting.extend(expose, convert, set)
}

/// `sunricher.extend.minimumPWM()`: genBasic `0x7809` in steps of 5.1, published as percent.
pub fn minimum_pwm() -> Extend {
    let setting = Setting(0x7809);
    let expose = Expose::numeric("minimum_pwm", access::ALL)
        .with_label("Minimum PWM")
        .with_description(
            "Power off the device and wait for 3 seconds before reconnecting to apply the settings.",
        )
        .with_value_min(json!(0))
        .with_value_max(json!(50))
        .with_unit("%")
        .with_value_step(json!(1));
    let convert: crate::devices::NativeFz = Arc::new(move |msg, _| {
        let value = setting.received(&msg.data)?.as_f64()?;
        Some(Payload::from_iter([(
            "minimum_pwm".to_string(),
            number_json(js::math_round(value / 5.1)),
        )]))
    });
    let set = SetImpl::Native(Arc::new(move |key, value, _| {
        let number = match value {
            Json::String(_) => js::parse_int(value),
            other => other
                .as_f64()
                .ok_or_else(|| not_a_number(js::type_of(other), &js::string(other), None))?,
        };
        if number.is_nan() {
            return Err(not_a_number("number", "NaN", None));
        }
        Ok(SetResult {
            actions: vec![setting.write_action(js::math_round(number * 5.1))],
            state: Payload::from_iter([(key.to_string(), number_json(number))]),
        })
    }));
    setting.extend(expose, convert, set)
}
