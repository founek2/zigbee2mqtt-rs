//! Vendor variants of `m.light()` (herdsman's `gledoptoLight`, `ledvanceLight`, `ikeaLight`, ...).

mod gledopto;
mod ledvance;

pub use gledopto::gledopto_light;
pub use ledvance::ledvance_light;

use std::sync::Arc;

use crate::devices::light::{LightArgs, light};
use crate::devices::{Action, Extend, Payload, SetImpl, SetResult, ToZigbee, ZclAction};
use crate::protocol::zcl::dt;

/// `mullerLichtLight(args)` (devices/muller_licht.ts): `m.light` and `tint_scene` (genBasic
/// `0x4005`, Müller Licht's manufacturer code; publishes no state).
pub fn muller_licht_light(args: &LightArgs) -> Extend {
    let mut ext = light(args);
    ext.to_zigbee.push(ToZigbee {
        keys: vec!["tint_scene".into()],
        set: Some(SetImpl::Native(Arc::new(|_, value, _| {
            let write = ZclAction::write(
                "genBasic",
                vec![("16389".into(), Some(dt::UINT8), value.clone())],
            )
            .manufacturer(Some(0x121b));
            Ok(SetResult {
                actions: vec![Action::Zcl(write)],
                state: Payload::new(),
            })
        }))),
        ..Default::default()
    });
    ext
}
