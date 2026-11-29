//! The first Aqara wall switches (QBKG03LM / 04LM / 11LM / 12LM / 21LM - 24LM) keep their
//! operation mode in genBasic `0xFF22` (left / only button) and `0xFF23` (right).

use std::sync::Arc;

use anyhow::{Result, bail};
use serde_json::{Value as Json, json};

use super::MANUFACTURER_CODE;
use super::switch::lookup_name;
use crate::devices::converters::fz;
use crate::devices::{
    Action, FromZigbee, GetImpl, Meta, Payload, REPORT, SetImpl, SetResult, ToZigbee, ZclAction,
};

fn mode_name(v: &Json, table: &[(i64, &'static str)]) -> Option<&'static str> {
    let v = v.as_i64()?;
    table.iter().find(|(k, _)| *k == v).map(|(_, n)| *n)
}

/// `lumi_operation_mode_basic`. herdsman takes the single button branch only for a definition
/// with a `meta` object without `multiEndpoint`; the definitions using it have either none or
/// `multiEndpoint`, so they all report `operation_mode_left` / `_right` (`single: false`).
pub fn fz_operation_mode_basic(single: bool) -> FromZigbee {
    fz(
        "genBasic",
        REPORT,
        vec![],
        Arc::new(move |msg, _| {
            let mut p = Payload::new();
            // a mode missing from the mapping is `undefined` and left out
            if single {
                let table = [(18, "control_relay"), (254, "decoupled")];
                if let Some(m) = msg.data.get("65314").and_then(|v| mode_name(v, &table)) {
                    p.insert("operation_mode".into(), json!(m));
                }
            } else {
                let table = [
                    (18, "control_left_relay"),
                    (34, "control_right_relay"),
                    (254, "decoupled"),
                ];
                for (key, button) in [("65314", "left"), ("65315", "right")] {
                    if let Some(m) = msg.data.get(key).and_then(|v| mode_name(v, &table)) {
                        p.insert(format!("operation_mode_{button}"), json!(m));
                    }
                }
            }
            Some(p)
        }),
    )
}

/// The genBasic attribute of the addressed button.
fn attribute(meta: &Meta, what: &str) -> Result<u16> {
    if !meta.endpoints.multi_endpoint {
        return Ok(0xff22);
    }
    match meta.endpoint_name {
        Some("left") => Ok(0xff22),
        Some("right") => Ok(0xff23),
        other => bail!(
            "Unsupported endpoint {} for {what} operation_mode.",
            other.unwrap_or("undefined")
        ),
    }
}

/// `lumi_switch_operation_mode_basic` (with `get: false` for `convertGet: null`).
pub fn tz_switch_operation_mode_basic(get: bool) -> ToZigbee {
    ToZigbee {
        keys: vec!["operation_mode".into()],
        set: Some(SetImpl::Native(Arc::new(|key, value, meta| {
            let mut target = value
                .get("state")
                .filter(|s| !s.is_null())
                .unwrap_or(value)
                .clone();
            let code = if meta.endpoints.multi_endpoint {
                let side = meta.endpoint_name.unwrap_or("undefined");
                // control_relay of a two button switch is the addressed side
                if target == json!("control_relay") {
                    target = json!(format!("control_{side}_relay"));
                }
                let table = [
                    ("control_left_relay", 0x12),
                    ("control_right_relay", 0x22),
                    ("decoupled", 0xfe),
                ];
                lookup_name(&target, &table)?
            } else {
                lookup_name(&target, &[("control_relay", 0x12), ("decoupled", 0xfe)])?
            };
            let attr = attribute(meta, "changing")?;
            Ok(SetResult {
                actions: vec![Action::Zcl(ZclAction::Write {
                    endpoint: Some(1),
                    cluster: "genBasic".into(),
                    attributes: vec![(attr.to_string(), Some(0x20), json!(code))],
                    manufacturer_code: Some(MANUFACTURER_CODE),
                    disable_response: false,
                })],
                state: Payload::from_iter([(key.to_string(), target)]),
            })
        }))),
        get: get.then(|| {
            GetImpl::Native(Arc::new(|_, meta| {
                Ok(vec![Action::Zcl(ZclAction::Read {
                    endpoint: None,
                    cluster: "genBasic".into(),
                    attributes: vec![attribute(meta, "getting")?.to_string()],
                    manufacturer_code: Some(MANUFACTURER_CODE),
                })])
            }))
        }),
        ..Default::default()
    }
}
