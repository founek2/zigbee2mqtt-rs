//! `shelly::*`: Shelly Gen4 extends and RPC.

use rhai::{Array, Dynamic, FuncRegistration, Module};
use serde_json::Value as Json;

use crate::devices::exposes::{Expose, access};
use crate::devices::script::convert::{endpoint_map, strings, to_json};
use crate::devices::script::{DeviceExpose, RhaiResult};
use crate::devices::{Extend, vendors};

pub(in crate::devices::script) fn shelly_module() -> Module {
    let mut m = Module::new();
    m.set_var("PROFILE", i64::from(vendors::shelly::PROFILE));
    m.set_var("ENDPOINT", i64::from(vendors::shelly::ENDPOINT));
    m.set_var(
        "MANUFACTURER_CODE",
        i64::from(vendors::shelly::MANUFACTURER_CODE),
    );
    FuncRegistration::new("custom_clusters")
        .set_into_module(&mut m, vendors::shelly::custom_clusters);
    FuncRegistration::new("presence_occupancy")
        .set_into_module(&mut m, vendors::shelly::presence_occupancy);
    FuncRegistration::new("ws90_scaled").set_into_module(
        &mut m,
        |cluster: &str, attribute: &str, name: &str, invalid: i64| {
            #[expect(clippy::cast_precision_loss, reason = "a ZCL non-value marker")]
            let invalid = invalid as f64;
            vendors::shelly::ws90::fz_scaled(cluster, attribute, name, invalid)
        },
    );
    FuncRegistration::new("ws90_calculated_values")
        .set_into_module(&mut m, vendors::shelly::ws90::calculated_values);
    // `extends.map(ws90IgnoreZeroFrames)`
    FuncRegistration::new("ws90_ignore_zero_frames").set_into_module(
        &mut m,
        |extends: Array| -> RhaiResult<Array> {
            extends
                .into_iter()
                .map(|e| {
                    let ext = e
                        .try_cast::<Extend>()
                        .ok_or("shelly::ws90_ignore_zero_frames: not a native extend")?;
                    vendors::shelly::ws90::ignore_zero_frames(ext)
                        .map(Dynamic::from)
                        .map_err(|e| e.to_string().into())
                })
                .collect()
        },
    );
    FuncRegistration::new("wifi_setup").set_into_module(&mut m, vendors::shelly::wifi_setup);
    FuncRegistration::new("window_covering")
        .set_into_module(&mut m, vendors::shelly::window_covering);
    FuncRegistration::new("fz_switch_inputs_events")
        .set_into_module(&mut m, || vendors::shelly::fz_switch_inputs_events(false));
    FuncRegistration::new("fz_switch_inputs_scene_events").set_into_module(&mut m, || {
        vendors::shelly::fz_switch_inputs_scene_events(false)
    });
    FuncRegistration::new("fz_one_switch_input_events")
        .set_into_module(&mut m, || vendors::shelly::fz_switch_inputs_events(true));
    FuncRegistration::new("fz_one_switch_input_scene_events").set_into_module(&mut m, || {
        vendors::shelly::fz_switch_inputs_scene_events(true)
    });
    FuncRegistration::new("fz_switch_input_type")
        .set_into_module(&mut m, vendors::shelly::fz_switch_input_type);
    FuncRegistration::new("fz_momentary_toggle_binding")
        .set_into_module(&mut m, vendors::shelly::fz_momentary_toggle_binding);
    FuncRegistration::new("tz_switch_input_type")
        .set_into_module(&mut m, vendors::shelly::tz_switch_input_type);
    FuncRegistration::new("tz_momentary_toggle_binding")
        .set_into_module(&mut m, vendors::shelly::tz_momentary_toggle_binding);
    FuncRegistration::new("rpc_setup").set_into_module(
        &mut m,
        |features: Array| -> RhaiResult<Extend> {
            vendors::shelly::rpc_setup(&strings(&Dynamic::from(features)))
                .map_err(|e| e.to_string().into())
        },
    );
    // shellySwitchInputExposes(device, endpoints): `switch_type` of each input endpoint present
    FuncRegistration::new("switch_input_exposes").set_into_module(
        &mut m,
        |e: Dynamic| -> RhaiResult<Array> {
            Ok(endpoint_map(Some(&e))?
                .into_iter()
                .map(|(name, id)| {
                    Dynamic::from(DeviceExpose {
                        exposes: vec![
                            Expose::enumeration(
                                "switch_type",
                                access::ALL,
                                vec!["toggle".into(), "momentary".into()],
                            )
                            .with_description("Switch input type")
                            .with_category("config")
                            .with_endpoint(&name),
                        ],
                        endpoints: vec![id],
                        dummy: true,
                        ..Default::default()
                    })
                })
                .collect())
        },
    );
    // shellyDeviceEndpoints: names only the endpoints the device has
    FuncRegistration::new("device_endpoints").set_into_module(
        &mut m,
        |e: Dynamic| -> RhaiResult<Extend> {
            Ok(Extend {
                endpoints: Some(crate::devices::EndpointNames {
                    map: endpoint_map(Some(&e))?,
                    existing_only: true,
                    multi_endpoint: true,
                    skip: vec![],
                }),
                ..Default::default()
            })
        },
    );
    fn rpc(method: &str, params: &Json) -> Array {
        vendors::shelly::rpc_send(method, params)
            .into_iter()
            .map(Dynamic::from)
            .collect()
    }
    FuncRegistration::new("rpc").set_into_module(&mut m, |method: &str| rpc(method, &Json::Null));
    FuncRegistration::new("rpc").set_into_module(&mut m, |method: &str, params: Dynamic| {
        rpc(method, &to_json(&params))
    });
    m
}
