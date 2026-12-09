//! Water amount units of the SWV-ZF / SWV-ZN valves. Firmware with the unified units (SWV-ZF2
//! from 1.0.9, the others from 1.1.0) adds the imperial gallon and the `unitOfWaterFlow`
//! attribute; older firmware only knows US gallon (0) and liter (1).

use serde_json::{Value as Json, json};

use crate::devices::{Action, ZclAction};
use model::database::DeviceRecord;
use protocol::zcl::dt;

use super::super::CLUSTER;

/// `featureGates.swvzne_supports_unified_imperial_gallon(device)`
pub(super) fn unified(device: Option<&DeviceRecord>) -> bool {
    device.is_some_and(|d| {
        let version = if d.model_id.as_deref() == Some("SWV-ZF2") {
            "1.0.9"
        } else {
            "1.1.0"
        };
        d.firmware_supports(version, true, None)
    })
}

/// The minimum firmware with unified units, for the warning when they are missing.
pub(super) fn unified_version(device: &DeviceRecord) -> &'static str {
    if device.model_id.as_deref() == Some("SWV-ZF2") {
        "1.0.9"
    } else {
        "1.1.0"
    }
}

/// `SWVZNENormalizeWaterFlowUnit`
pub(super) fn normalize(value: Option<&Json>) -> Option<&'static str> {
    match value?.as_str()? {
        "gallon" | "US gallon" | "us_gallon" => Some("us_gallon"),
        "liter" => Some("liter"),
        "imperial_gallon" => Some("imperial_gallon"),
        _ => None,
    }
}

/// `SWVZNELitersPerWaterFlowUnit`
pub(super) fn liters_per(unit: &str) -> f64 {
    match unit {
        "us_gallon" => 3.785_411_784,
        "imperial_gallon" => 4.546_09,
        _ => 1.0,
    }
}

/// `SWVZNEUnifiedWaterFlowUnitByCode` (`unitOfWaterFlow`: 0 liter, 1 US gallon, 2 imperial)
pub(super) const FLOW_UNITS: [&str; 3] = ["liter", "us_gallon", "imperial_gallon"];

/// `SWVZNEIrrigationAmountUnitFromDeviceCode`: the amount unit of settings, plans and status
/// (0 US gallon, 1 liter, 2 imperial gallon with unified units).
pub(super) fn amount_unit(code: u8, device: Option<&DeviceRecord>) -> Option<&'static str> {
    let units: &[&str] = if unified(device) {
        &["us_gallon", "liter", "imperial_gallon"]
    } else {
        &["us_gallon", "liter"]
    };
    units.get(usize::from(code)).copied()
}

/// `SWVZNEIrrigationAmountUnitToDeviceCode`
pub(super) fn amount_unit_code(unit: Option<&Json>, device: Option<&DeviceRecord>) -> Option<u8> {
    match normalize(unit)? {
        "us_gallon" => Some(0),
        "liter" => Some(1),
        _ if unified(device) => Some(2),
        _ => None,
    }
}

/// An amount in `from` converted to `to`, rounded like herdsman (`Math.round(liters / per)`).
pub(super) fn convert(liters: f64, to: &str) -> f64 {
    protocol::js::math_round(liters / liters_per(to))
}

/// `entity.write(customClusterEwelink, {[id]: {value: {elementType: UINT8, elements}, type: ARRAY}})`
pub(super) fn write_array(id: u16, elements: &[u8]) -> Action {
    let value = json!({"elementType": dt::UINT8, "elements": elements});
    Action::Zcl(ZclAction::write(
        CLUSTER,
        vec![(id.to_string(), Some(dt::ARRAY), value)],
    ))
}

/// The bytes of an ARRAY attribute value (`new Uint8Array(value)`).
pub(super) fn bytes(value: &Json) -> Option<Vec<u8>> {
    let items = value.as_array()?;
    Some(
        items
            .iter()
            .map(|v| {
                u8::try_from(protocol::js::to_uint32(protocol::js::number(v)) & 0xff).unwrap_or(0)
            })
            .collect(),
    )
}

/// `exposeCompositeEndpoints`: one copy per endpoint, only the outer property gets the endpoint
/// suffix (unlike [`Expose::with_endpoint`]).
pub(super) fn composite_endpoints(
    expose: crate::devices::exposes::Expose,
    endpoint_names: Option<&[String]>,
) -> Vec<crate::devices::exposes::Expose> {
    let Some(names) = endpoint_names else {
        return vec![expose];
    };
    names
        .iter()
        .map(|name| {
            let mut e = expose.clone();
            e.endpoint = Some(name.clone());
            if let Some(p) = &e.property {
                e.property = Some(format!("{p}_{name}"));
            }
            e
        })
        .collect()
}

/// Whether `msg` comes from one of the extend's `endpointNames` (any endpoint without names).
pub(super) fn from_endpoints(
    names: Option<&[String]>,
    meta: &crate::devices::Meta,
    msg: &crate::devices::ZclMessage,
) -> bool {
    names.is_none_or(|names| {
        meta.endpoint_name_of(msg)
            .is_some_and(|n| names.contains(&n))
    })
}
