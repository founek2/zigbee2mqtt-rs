//! Philips Hue: `philips.m.light()` (lib/philips.ts) — `m.light` whose core keys go through
//! `philipsLightTz` (standard converters, or the `manuSpecificPhilips2` protocol with the
//! `hue_native_control` option), Hue power on behavior, Hue effects and gradients.

mod codec;
mod light;
mod scenes;
mod tz;

use serde_json::json;

use crate::devices::exposes::{Expose, access};
use crate::devices::extends::expose_endpoints;
use crate::devices::light::{LightArgs, light};
use crate::devices::{Action, Extend, GetImpl, Meta, SetImpl, ZclAction};
use crate::protocol::zcl::{CustomAttribute, CustomCluster, dt};

/// `Zcl.ManufacturerCode.SIGNIFY_NETHERLANDS_B_V`
pub const MANUFACTURER: u16 = 0x100b;

/// Whether the endpoint the light's commands go to (the first with genOnOff) has `cluster`
/// (herdsman `entity.supportsInputCluster`).
fn supports(meta: &Meta, cluster: &str) -> bool {
    let Some(id) =
        crate::protocol::zcl::Clusters::new(&[philips2_cluster()]).resolve_cluster(cluster)
    else {
        return false;
    };
    let d = meta.device;
    let endpoint = d
        .ep_list
        .iter()
        .filter_map(|e| d.endpoint(*e))
        .find(|e| e.in_cluster_list.contains(&0x0006))
        .or_else(|| d.first_endpoint().and_then(|e| d.endpoint(e)));
    endpoint.is_some_and(|e| e.in_cluster_list.contains(&id))
}

/// `multiColor` with a Philips2 payload
fn multi_color(payload: Vec<u8>) -> Action {
    Action::Zcl(
        ZclAction::command("manuSpecificPhilips2", 0x00, payload).manufacturer(Some(MANUFACTURER)),
    )
}

/// Read of the `manuSpecificPhilips2` state
fn read_state() -> Action {
    Action::Zcl(ZclAction::read("manuSpecificPhilips2", ["state"]).manufacturer(Some(MANUFACTURER)))
}

fn philips2_cluster() -> CustomCluster {
    CustomCluster {
        id: 0xfc03,
        name: "manuSpecificPhilips2".into(),
        attributes: vec![CustomAttribute {
            id: 0x0002,
            name: "state".into(),
            data_type: dt::OCTET_STR,
            manufacturer_code: None,
        }],
        manufacturer_code: Some(MANUFACTURER),
    }
}

/// `addManuSpecificPhilips2Cluster()` / `addManuSpecificPhilips3Cluster()`
pub fn custom_clusters() -> Vec<CustomCluster> {
    vec![
        philips2_cluster(),
        CustomCluster {
            id: 0xfc01,
            name: "manuSpecificPhilips3".into(),
            attributes: vec![],
            manufacturer_code: Some(MANUFACTURER),
        },
    ]
}

/// The effect, gradient and Philips2 exposes (`hueEffect` / `gradient`).
fn effect_exposes(color: bool, gradient: bool) -> Vec<Expose> {
    let values = |v: &[&str]| v.iter().map(|s| json!(s)).collect::<Vec<_>>();
    let mut exposes = vec![];
    if gradient {
        let scenes: Vec<&str> = scenes::GRADIENT_SCENES.iter().map(|(n, _)| *n).collect();
        exposes.push(Expose::enumeration(
            "gradient_scene",
            access::SET,
            values(&scenes),
        ));
        exposes.push(
            Expose::list(
                "gradient",
                access::ALL,
                Expose::text("hex", access::ALL)
                    .with_description("Color in RGB HEX format (eg #663399)"),
            )
            .with_length(1, 9)
            .with_description("List of RGB HEX colors"),
        );
    }
    let mut effects = vec!["blink", "breathe", "okay", "channel_change", "candle"];
    if color {
        effects.extend(["fireplace", "colorloop"]);
    }
    effects.extend([
        "sunset",
        "sunrise",
        "sparkle",
        "opal",
        "glisten",
        "underwater",
        "cosmos",
        "sunbeam",
        "enchant",
        "none",
        "finish_effect",
        "stop_effect",
        "stop_hue_effect",
    ]);
    exposes.push(Expose::enumeration(
        "effect",
        access::STATE_SET,
        values(&effects),
    ));
    exposes.push(
        Expose::numeric("effect_speed", access::STATE_SET)
            .with_value_min(json!(0))
            .with_value_max(json!(1))
            .with_value_step(json!(0.01))
            .with_description("Animation speed for the active effect (0=slowest, 1=fastest)"),
    );
    exposes.push(Expose::text("effect_color", access::SET).with_description(
        "Set the base color of the active effect without stopping it (hex e.g. #FF4400, or JSON {\"x\":0.6,\"y\":0.3})",
    ));
    if gradient {
        exposes.push(
            Expose::enumeration("gradient_style", access::ALL, values(&["linear", "scattered", "mirrored"]))
                .with_description("Gradient rendering style: linear (smooth blend), scattered (color per segment), mirrored (symmetric from center)"),
        );
        for (name, description) in [
            (
                "gradient_scale",
                "Gradient scale (0=auto fit, 1.0+=number of colors visible)",
            ),
            (
                "gradient_offset",
                "Gradient color offset (0=start from first color)",
            ),
        ] {
            exposes.push(
                Expose::numeric(name, access::SET)
                    .with_value_min(json!(0))
                    .with_value_max(json!(31))
                    .with_value_step(json!(0.125))
                    .with_description(description),
            );
        }
    }
    exposes
}

/// `philips.m.light(args)`: `args` are those `m.light` gets (Philips defaults applied:
/// `turnsOffAtBrightness1`, `effect: false` with Hue effects, colors in xy + hs, enhanced hue).
pub fn philips_light(args: &LightArgs, hue_effect: bool, gradient: bool) -> Extend {
    let mut ext = light(args);
    let standard = std::mem::take(&mut ext.to_zigbee);
    let inner: light::Inner = standard
        .iter()
        .map(|t| {
            let set = match &t.set {
                Some(SetImpl::Native(f)) => Some(f.clone()),
                _ => None,
            };
            let get = match &t.get {
                Some(GetImpl::Native(f)) => Some(GetImpl::Native(f.clone())),
                _ => None,
            };
            (t.keys.clone(), set, get)
        })
        .collect();
    ext.to_zigbee = vec![
        light::philips_light_tz(inner),
        tz::hue_power_on_behavior(),
        tz::hue_power_on_error(),
    ];
    // the standard converters with the keys philipsLightTz doesn't claim
    for mut t in standard {
        let all = t.keys.len();
        t.keys.retain(|k| !light::claimed(k));
        if !t.keys.is_empty() || all == 0 {
            ext.to_zigbee.push(t);
        }
    }
    if hue_effect || gradient {
        ext.to_zigbee.push(tz::effect());
        if gradient {
            ext.to_zigbee.extend([tz::gradient_scene(), tz::gradient()]);
        }
        ext.from_zigbee.push(tz::fz_philips2());
        let names = args.endpoint_names.as_deref();
        ext.exposes.extend(
            effect_exposes(args.color.is_some(), gradient)
                .into_iter()
                .flat_map(|e| expose_endpoints(e, names)),
        );
    }
    ext.custom_clusters.extend(custom_clusters());
    ext
}
