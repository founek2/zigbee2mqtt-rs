//! SIMON i7 switches: the pairing definitions' configure (`remapNeutralNonNeutral`) sets the
//! retail model ID from the power source and device type.

use serde_json::json;

use super::*;

/// The model ID the configure of `model_id` sets for a device of `device_type` and
/// `power_source` (`None`: none).
fn remapped(model_id: &str, device_type: DeviceType, power_source: Option<&str>) -> Option<Json> {
    let reg = registry();
    let def = reg.find(Some(model_id), None).expect(model_id);
    let dev = DeviceRecord {
        device_type,
        power_source: power_source.map(Into::into),
        ..device(model_id)
    };
    // the branch of the condition: then nested in the other branch
    let mut actions = vec![def.configure.last().unwrap().clone()];
    while let Some(Action::IfDevice { .. }) = actions.first() {
        let lowered = actions[0].lower().unwrap();
        actions = device_actions(&reg, &def, &dev, &EMPTY, &lowered);
    }
    match actions.as_slice() {
        [] => None,
        [
            Action::SetDeviceField {
                field: DeviceField::ModelId,
                value,
                ..
            },
        ] => Some(value.clone()),
        other => panic!("{other:?}"),
    }
}

#[test]
fn simon_pairing_models_are_remapped() {
    let mains = Some("Mains (single phase)");
    assert_eq!(
        remapped("S2100-1001", DeviceType::Router, mains),
        Some(json!("70E838TY"))
    );
    assert_eq!(
        remapped("S2100-1002", DeviceType::EndDevice, None),
        Some(json!("70E851TY"))
    );
    let unknown = Some("Unknown");
    assert_eq!(
        remapped("S2100-1003", DeviceType::EndDevice, unknown),
        Some(json!("70E852TY"))
    );
    // neither: a battery end device, a router of unknown power
    assert_eq!(
        remapped("S2100-1001", DeviceType::EndDevice, Some("Battery")),
        None
    );
    assert_eq!(remapped("S2100-1001", DeviceType::Router, None), None);
}
