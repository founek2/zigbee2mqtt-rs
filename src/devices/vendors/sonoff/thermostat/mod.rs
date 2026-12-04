//! SONOFF TRV-ZBT / TRV-ZBL valves and the TP-WGZBA thermostat panel (herdsman
//! `sonoffExtend.trvzbt*` / `tpWgzba*`): both families share the custom cluster layout, the
//! schedule groups, the temporary modes and the temperature control history, so each extend
//! takes the [`Panel`] it is for.

mod history;
mod linkage;
mod panel;
mod schedule;
mod temporary;

use std::str::FromStr;
use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::devices::converters::fz;
use crate::devices::exposes::{Expose, access};
use crate::devices::utils::assert_string;
use crate::devices::{
    Action, Extend, GetImpl, MessageType, NativeGet, NativeSet, Payload, REPORT, SetImpl,
    SetResult, ToZigbee, ZclAction,
};

use super::helpers::{parse_raw_command, state};

pub use history::temperature_control_history;
pub use linkage::{remote_temperature_linkage, remote_temperature_source};
pub use panel::{
    factory_reset, ntc_temperature, relay_output, temperature_hysteresis, time_period,
};
pub use schedule::{read_schedule_on_configure, weekly_schedule};
pub use temporary::temporary_mode;

/// The device family an extend is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    /// TRV-ZBT and TRV-ZBL (`customSonoffTrvzbt`)
    TrvZbt,
    /// TP-WGZBA (`customSonoffTpWgzba`)
    TpWgzba,
}

impl Panel {
    pub fn cluster(self) -> &'static str {
        match self {
            Self::TrvZbt => "customSonoffTrvzbt",
            Self::TpWgzba => "customSonoffTpWgzba",
        }
    }

    /// The model herdsman names in descriptions and logs.
    fn label(self) -> &'static str {
        match self {
            Self::TrvZbt => "TRV-ZBT",
            Self::TpWgzba => "TP-WGZBA",
        }
    }
}

impl FromStr for Panel {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> anyhow::Result<Self> {
        match s {
            "TRV-ZBT" => Ok(Self::TrvZbt),
            "TP-WGZBA" => Ok(Self::TpWgzba),
            _ => anyhow::bail!("unknown SONOFF thermostat '{s}', expected TRV-ZBT or TP-WGZBA"),
        }
    }
}

/// A converter for `keys`.
fn converter(keys: &[&str], set: Option<NativeSet>, get: Option<NativeGet>) -> ToZigbee {
    ToZigbee {
        endpoints: None,
        keys: keys.iter().map(|k| (*k).to_string()).collect(),
        options: vec![],
        set: set.map(SetImpl::Native),
        get: get.map(GetImpl::Native),
    }
}

fn read(cluster: &str, attributes: &[&str]) -> Action {
    Action::Zcl(ZclAction::read(cluster, attributes.iter().copied()))
}

/// `convertGet: entity.read(cluster, attributes)`
fn get_read(cluster: &'static str, attributes: &[&'static str]) -> NativeGet {
    let attributes = attributes.to_vec();
    Arc::new(move |_, _| Ok(vec![read(cluster, &attributes)]))
}

/// `entity.command(cluster, name, {data}, {disableDefaultResponse: true})`
fn command(cluster: &str, id: u8, data: Vec<u8>) -> Action {
    Action::Zcl(ZclAction::command(cluster, id, data).disable_response(true))
}

/// `entity.write(cluster, {attribute: value})`
fn write(cluster: &str, attribute: &str, value: Json) -> Action {
    Action::Zcl(ZclAction::write(
        cluster,
        vec![(attribute.into(), None, value)],
    ))
}

/// A converter of attribute reports / read responses of `cluster` that only looks at `attribute`.
fn fz_attribute(
    cluster: &str,
    attribute: &'static str,
    f: impl Fn(&Json) -> Option<Payload> + Send + Sync + 'static,
) -> crate::devices::FromZigbee {
    fz(
        cluster,
        REPORT,
        vec![],
        Arc::new(move |msg, _| f(msg.data.get(attribute)?)),
    )
}

/// The bytes of an ARRAY value (`zclArrayValueToBytes`: `Number(item) & 0xff`).
fn array_bytes(value: &Json) -> Option<Vec<u8>> {
    let items = value
        .as_array()
        .or_else(|| value.get("elements")?.as_array())?;
    Some(
        items
            .iter()
            .map(|v| (crate::js::to_int32(crate::js::number(v)) & 0xff) as u8)
            .collect(),
    )
}

/// TRV-ZBT `sonoffTrvzbtFaultCodeLookup`: bit → fault
const FAULTS: [&str; 6] = [
    "temperature_sensor_issue_detected",
    "valve_adjustment_issue_detected",
    "battery_too_low_please_replace_the_batteries",
    "battery_too_low_for_firmware_upgrade",
    "battery_status_abnormal",
    "external_temperature_sensor_connection_issue",
];

/// `formatSonoffTrvzbtFaultCode`: the faults of the low 16 bits, "none" or "unknown".
fn format_fault_code(value: &Json) -> String {
    let code = crate::js::number(value);
    if code.fract() != 0.0 || !(0.0..=f64::from(u32::MAX)).contains(&code) {
        return "unknown".into();
    }
    #[expect(
        clippy::cast_possible_truncation,
        reason = "an integer in u32 range, checked above"
    )]
    let bits = (code as u32) & 0xffff;
    let mut faults: Vec<&str> = (0u32..)
        .zip(FAULTS)
        .filter(|(bit, _)| bits & (1 << bit) != 0)
        .map(|(_, f)| f)
        .collect();
    if faults.is_empty() {
        return if bits == 0 { "none" } else { "unknown" }.into();
    }
    if bits & !0x3f != 0 {
        faults.push("unknown");
    }
    faults.join(", ")
}

/// `sonoffExtend.trvzbtFaultCode()`
pub fn fault_code() -> Extend {
    let cluster = Panel::TrvZbt.cluster();
    Extend {
        exposes: vec![
            Expose::text("fault_status", access::STATE_GET)
                .with_label("Fault status")
                .with_category("diagnostic")
                .with_description("Reports the current device fault condition."),
        ],
        from_zigbee: vec![fz_attribute(cluster, "faultCode", |v| {
            Some(state("fault_status", json!(format_fault_code(v))))
        })],
        to_zigbee: vec![converter(
            &["fault_status"],
            None,
            Some(get_read(cluster, &["faultCode"])),
        )],
        ..Default::default()
    }
}

/// `sonoffExtend.motorTravelCalibrationStatus()`
pub fn motor_travel_calibration_status() -> Extend {
    let cluster = Panel::TrvZbt.cluster();
    let key = "motor_travel_calibration_status";
    Extend {
        exposes: vec![
            Expose::text(key, access::STATE_GET)
                .with_category("diagnostic")
                .with_description("Motor travel calibration status"),
        ],
        from_zigbee: vec![fz_attribute(
            cluster,
            "motorTravelCalibrationStatus",
            move |v| {
                let ok = crate::js::number(v) == 0.0;
                Some(state(key, json!(if ok { "success" } else { "fail" })))
            },
        )],
        to_zigbee: vec![converter(
            &[key],
            None,
            Some(get_read(cluster, &["motorTravelCalibrationStatus"])),
        )],
        ..Default::default()
    }
}

/// `sonoffExtend.trvzbtHvacNotification()` / `tpWgzbaHvacNotification()`
pub fn hvac_notification(panel: Panel) -> Extend {
    Extend {
        exposes: vec![
            Expose::binary(
                "open_window_detected",
                access::STATE,
                json!(true),
                json!(false),
            )
            .with_description("Indicates whether open window detection was triggered."),
        ],
        from_zigbee: vec![fz_attribute(
            panel.cluster(),
            "hvacMessageNotification",
            |v| {
                let data = array_bytes(v)?;
                if data.len() < 3 || data[0] != 0x00 || data[1] < 1 {
                    return None;
                }
                Some(state("open_window_detected", json!(data[2] == 0x01)))
            },
        )],
        ..Default::default()
    }
}

/// `sonoffExtend.trvzbtBluetoothPairing()`: command 0x10 `[3, 1, start / stop]`, answered with
/// `[3, status]`.
pub fn bluetooth_pairing() -> Extend {
    const COMMAND: u8 = 0x10;
    let cluster = Panel::TrvZbt.cluster();
    let from_zigbee = fz(
        cluster,
        [MessageType::Raw],
        vec![],
        Arc::new(|msg, _| {
            let (COMMAND, payload) = parse_raw_command(msg.frame()?)? else {
                return None;
            };
            if payload.len() < 2 || payload[0] != 0x03 {
                return None;
            }
            let status = if payload[1] == 0x00 {
                "success"
            } else {
                "fail"
            };
            Some(state("bluetooth_pairing_status", json!(status)))
        }),
    );
    let set: NativeSet = Arc::new(move |key, value, _| {
        let event = match assert_string(value, Some(key))? {
            "start" => 0x01,
            "stop" => 0x02,
            _ => anyhow::bail!("Invalid {key}: expected start or stop"),
        };
        Ok(SetResult {
            actions: vec![command(cluster, COMMAND, vec![0x03, 0x01, event])],
            state: state(key, value.clone()),
        })
    });
    Extend {
        exposes: vec![
            Expose::enumeration(
                "bluetooth_pairing",
                access::SET,
                vec![json!("start"), json!("stop")],
            )
            .with_description("Start or stop TRV-ZBT Bluetooth pairing mode."),
            Expose::enumeration(
                "bluetooth_pairing_status",
                access::STATE,
                vec![json!("success"), json!("fail")],
            )
            .with_description("Result of the Bluetooth pairing command."),
        ],
        from_zigbee: vec![from_zigbee],
        to_zigbee: vec![converter(&["bluetooth_pairing"], Some(set), None)],
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fault_codes_like_herdsman() {
        assert_eq!(format_fault_code(&json!(0)), "none");
        assert_eq!(
            format_fault_code(&json!(0x0a02_0005)),
            "temperature_sensor_issue_detected, battery_too_low_please_replace_the_batteries"
        );
        assert_eq!(format_fault_code(&json!(0x40)), "unknown");
        assert_eq!(
            format_fault_code(&json!(0x41)),
            "temperature_sensor_issue_detected, unknown"
        );
        assert_eq!(format_fault_code(&json!(-1)), "unknown");
    }
}
