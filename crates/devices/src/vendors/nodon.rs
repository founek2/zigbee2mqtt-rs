//! NodOn (lib/nodon.ts): `nodonPilotWire(configureReporting)`'s pilot wire mode, which NodOn's
//! modules and those built on them (ADEO, VAV) share. The definition adds the custom cluster
//! `customClusterNodOnPilotWire` (0xfc00, manufacturer NodOn) before it.

use std::sync::Arc;

use serde_json::json;

use crate::converters::fz;
use crate::exposes::{Expose, access};
use crate::utils::get_from_lookup;
use crate::{
    Action, Extend, NativeSet, Payload, REPORT, ReportingItem, SetResult, ToZigbee, ZclAction,
};

const CLUSTER: &str = "customClusterNodOnPilotWire";
const MANUFACTURER_CODE: u16 = 4747;

/// `utils.getFromLookup`'s lookup of the set, in herdsman's order
const MODES: [(&str, u8); 6] = [
    ("off", 0),
    ("comfort", 1),
    ("eco", 2),
    ("frost_protection", 3),
    ("comfort_-1", 4),
    ("comfort_-2", 5),
];

/// `e.pilot_wire_mode()`
fn expose() -> Expose {
    let values = [
        "comfort",
        "eco",
        "frost_protection",
        "off",
        "comfort_-1",
        "comfort_-2",
    ];
    Expose::enumeration("pilot_wire_mode", access::ALL, values.iter().map(|v| json!(v)).collect())
        .with_description("Controls the target temperature of the heater, with respect to the temperature set on that heater. Possible values: comfort (target temperature = heater set temperature) eco (target temperature = heater set temperature - 3.5°C), frost_protection (target temperature = 7 to 8°C), off (heater stops heating), and the less commonly used comfort_-1 (target temperature = heater set temperature - 1°C), comfort_-2 (target temperature = heater set temperature - 2°C),.")
}

/// `nodonPilotWire(configureReporting)[1]`: the mode, "unknown" for one it doesn't know; set with
/// `setMode`. Configure binds the cluster on endpoint 1, then configures the mode's reporting or
/// reads it.
pub fn pilot_wire(configure_reporting: bool) -> Extend {
    let convert = Arc::new(|msg: &crate::ZclMessage, _: &crate::Meta| {
        let mode = msg.data.get("mode");
        let name = MODES
            .iter()
            .find(|(_, id)| mode.and_then(serde_json::Value::as_u64) == Some(u64::from(*id)));
        let name = name.map_or_else(
            || {
                tracing::warn!(
                    "wrong mode : {}",
                    protocol::js::string(mode.unwrap_or(&json!(null)))
                );
                "unknown"
            },
            |(n, _)| *n,
        );
        Some(Payload::from_iter([(
            "pilot_wire_mode".into(),
            json!(name),
        )]))
    });
    let set: NativeSet = Arc::new(|key, value, _| {
        let mode = *get_from_lookup(value, &MODES)?;
        Ok(SetResult {
            actions: vec![crate::converters::command(CLUSTER, 0, vec![mode])],
            state: Payload::from_iter([(key.to_string(), value.clone())]),
        })
    });
    let to_zigbee = ToZigbee::new(["pilot_wire_mode"])
        .with_set(set)
        .on_get(|_, _| {
            let read = ZclAction::read(CLUSTER, ["0"]).manufacturer(MANUFACTURER_CODE);
            Ok(vec![Action::Zcl(read)])
        });
    let bind = ZclAction::Bind {
        endpoint: Some(1),
        cluster: CLUSTER.into(),
        to: None,
    };
    let then = if configure_reporting {
        ZclAction::configure_reporting(CLUSTER, ReportingItem::new("mode", 1, 3600, json!(0)))
    } else {
        ZclAction::read(CLUSTER, ["mode"])
    };
    Extend {
        exposes: vec![expose()],
        from_zigbee: vec![fz(CLUSTER, REPORT, vec![], convert)],
        to_zigbee: vec![to_zigbee],
        configure: vec![Action::Zcl(bind), Action::Zcl(then.endpoint(Some(1)))],
        ..Extend::default()
    }
}
