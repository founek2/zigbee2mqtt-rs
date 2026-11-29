//! The less common `tuyaOnOff` options: `powerOnBehavior3`, `switchTypeCurtain`,
//! `backlightModeLowMediumHigh`, `indicatorModeNoneRelayPos` and `switchMode`.

use std::sync::Arc;

use serde_json::{Value as Json, json};

use super::converters::{fz_lookup, tz_backlight_indicator_mode, tz_lookup};
use super::{Feature, OnOffOptions, Parts, enum_config};
use crate::devices::converters::{lookup, table, write};
use crate::devices::exposes::access;
use crate::devices::extends::{AttributeArgs, enum_lookup};
use crate::devices::{Extend, Payload, SetImpl, SetResult, ToZigbee};

fn add(p: &mut Parts, ext: Extend) {
    p.exposes.push((Feature::On, ext.exposes));
    p.from_zigbee.extend(ext.from_zigbee);
    p.to_zigbee.extend(ext.to_zigbee);
}

fn lookup_pairs(pairs: &[(&str, i64)]) -> Vec<(String, Json)> {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_string(), json!(v)))
        .collect()
}

/// `m.enumLookup` once, or once per endpoint (`endpointName`).
fn enum_per_endpoint(
    o: &OnOffOptions,
    p: &mut Parts,
    attr: (&str, &str, Option<u8>),
    name: &str,
    pairs: &[(&str, i64)],
    description: &dyn Fn(Option<&str>) -> String,
) {
    let (cluster, attribute, data_type) = attr;
    let args = |ep: Option<&str>| AttributeArgs {
        name: name.into(),
        cluster: cluster.into(),
        attribute: attribute.into(),
        data_type,
        description: description(ep),
        access: access::ALL,
        reporting: None,
        entity_category: Some("config".into()),
        label: None,
        manufacturer_code: None,
        endpoint_names: ep.map(|e| vec![e.to_string()]),
    };
    match &o.endpoints {
        Some(eps) if !eps.is_empty() => {
            for ep in eps {
                add(p, enum_lookup(args(Some(ep)), lookup_pairs(pairs)));
            }
        }
        _ => add(p, enum_lookup(args(None), lookup_pairs(pairs))),
    }
}

/// `powerOnBehavior3`: manuSpecificTuya `0x4002`.
pub(super) fn power_on_behavior3(o: &OnOffOptions, p: &mut Parts) {
    enum_per_endpoint(
        o,
        p,
        ("manuSpecificTuya", "16386", Some(0x30)),
        "power_on_behavior",
        &[("off", 0), ("on", 1), ("previous", 2)],
        &|_| "Controls the behavior when the device is powered on after power loss".into(),
    );
}

/// `switchTypeCurtain`
pub(super) fn switch_type_curtain(p: &mut Parts) {
    const TYPES: &[(u64, &str)] = &[
        (0, "flip-switch"),
        (1, "sync-switch"),
        (2, "button-switch"),
        (3, "button2-switch"),
    ];
    p.feature(
        &Feature::On,
        vec![enum_config(
            "switch_type_curtain",
            &[
                "flip-switch",
                "sync-switch",
                "button-switch",
                "button2-switch",
            ],
            "External switch type",
        )],
        vec![fz_lookup(
            "manuSpecificTuya3",
            "switchType",
            "switch_type_curtain",
            TYPES,
            false,
        )],
        vec![tz_lookup(
            "switch_type_curtain",
            "manuSpecificTuya3",
            "switchType",
            &[
                ("flip-switch", 0),
                ("sync-switch", 1),
                ("button-switch", 2),
                ("button2-switch", 3),
            ],
        )],
    );
}

/// `backlightModeLowMediumHigh`
pub(super) fn backlight_low_medium_high(p: &mut Parts) {
    p.feature(
        &Feature::On,
        vec![enum_config(
            "backlight_mode",
            &["low", "medium", "high"],
            "Intensity of the backlight",
        )],
        vec![fz_lookup(
            "genOnOff",
            "tuyaBacklightMode",
            "backlight_mode",
            &[(0, "low"), (1, "medium"), (2, "high")],
            false,
        )],
        vec![tz_backlight_indicator_mode()],
    );
}

/// `tuya.tz.backlight_indicator_mode_none_relay_pos`: backlight on / off in `tuyaBacklightSwitch`,
/// the indicator in `tuyaBacklightMode`.
fn tz_backlight_indicator_none_relay_pos() -> ToZigbee {
    let backlight = table(&[("off", 0), ("on", 1)]);
    let indicator = table(&[("none", 0), ("relay", 1), ("pos", 2)]);
    ToZigbee {
        keys: vec!["backlight_mode".into(), "indicator_mode".into()],
        set: Some(SetImpl::Native(Arc::new(move |key, value, _| {
            let (values, attribute) = if key == "backlight_mode" {
                (&backlight, "tuyaBacklightSwitch")
            } else {
                (&indicator, "tuyaBacklightMode")
            };
            Ok(SetResult {
                actions: vec![write("genOnOff", attribute, lookup(value, values)?.clone())],
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        }))),
        ..Default::default()
    }
}

/// `indicatorModeNoneRelayPos`
pub(super) fn indicator_none_relay_pos(p: &mut Parts) {
    p.feature(
        &Feature::On,
        vec![enum_config(
            "indicator_mode",
            &["none", "relay", "pos"],
            "Mode of the indicator light",
        )],
        vec![fz_lookup(
            "genOnOff",
            "tuyaBacklightMode",
            "indicator_mode",
            &[(0, "none"), (1, "relay"), (2, "pos")],
            false,
        )],
        vec![tz_backlight_indicator_none_relay_pos()],
    );
}

/// `switchMode`: `tuyaSwitchMode` (manuSpecificTuya3 `switchMode`) once or per endpoint.
pub(super) fn switch_mode(o: &OnOffOptions, p: &mut Parts) {
    enum_per_endpoint(
        o,
        p,
        ("manuSpecificTuya3", "switchMode", None),
        "switch_mode",
        &[("switch", 0), ("scene", 1)],
        &|ep| match ep {
            Some(e) => format!("Switch mode {e}"),
            None => "Switch mode".into(),
        },
    );
}
