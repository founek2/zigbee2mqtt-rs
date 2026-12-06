//! Requests shared by the Lumi converters (`manufacturerOptions.lumi`).

use serde_json::Value as Json;

use super::MANUFACTURER_CODE;
use crate::devices::{Action, ZclAction};

/// A request with `manufacturerOptions.lumi` (the Lumi manufacturer code).
pub(super) fn lumi(action: ZclAction) -> Action {
    Action::Zcl(action.manufacturer(MANUFACTURER_CODE))
}

/// `entity.write(cluster, {id: {value, type}}, manufacturerOptions.lumi)`
pub(super) fn lumi_write_to(cluster: &str, attribute: u16, data_type: u8, value: Json) -> Action {
    lumi(ZclAction::write(
        cluster,
        vec![(attribute.to_string(), Some(data_type), value)],
    ))
}

/// `entity.write("manuSpecificLumi", {attr: {value, type}}, manufacturerOptions.lumi)`
pub(crate) fn lumi_write(attribute: u16, data_type: u8, value: Json) -> Action {
    lumi_write_to("manuSpecificLumi", attribute, data_type, value)
}

/// `entity.read("manuSpecificLumi", [attr], manufacturerOptions.lumi)`
pub(crate) fn lumi_read(attribute: u16) -> Action {
    lumi(ZclAction::read(
        "manuSpecificLumi",
        vec![attribute.to_string()],
    ))
}
