use std::path::Path;

use serde_json::Value as Json;

use std::sync::Arc;

use super::*;
use model::database::DeviceRecord;
use protocol::types::DeviceType;
use reporting::{action_reporting, reporting_of};

mod adurosmart;
mod aqara;
mod bosch;
mod covers;
mod custom_clusters;
mod develco;
mod device_functions;
mod diy_ptvo;
mod easyiot;
mod elko;
mod extends;
mod external;
mod function_args;
mod generate;
mod generic;
mod green_power;
mod green_power_devices;
mod ha_discovery;
mod heatzy;
mod heiman;
mod herdsman_fixtures;
mod herdsman_steps;
mod hue_devices;
mod ias;
mod ias_ace;
mod ikea;
mod ikea_remotes;
mod imports;
mod legacy;
mod legacy_converters;
mod legrand;
mod librasoft;
mod lidl;
mod light_reads;
mod lights;
mod live;
mod local_buttons;
mod local_converters;
mod local_extends;
mod local_meters;
mod locks;
mod locks_vendor;
mod lowering;
mod lumi;
mod lytko;
mod modern_args;
mod modern_extras;
mod nodon;
mod non_values;
mod nous;
mod philips;
mod polls;
mod pushok;
mod read_then;
mod registry;
mod repenic_ltd;
mod reporting;
mod salus;
mod scenes;
mod schneider;
mod shelly;
mod simon;
mod sinope;
mod slacky_diy;
mod somfy;
mod sonoff;
mod stateful_buttons;
mod stateful_climate;
mod stateful_controls;
mod stateful_sensors;
mod sunricher;
mod terncy;
mod thermostat_vendors;
mod thermostats;
mod tuya;
mod vendor_extends;
mod vendor_locals;
mod vendor_locals2;
mod via_level;
mod zha_ports;
mod zosung;

/// An empty payload for the whole test run (no options, state or message).
pub(super) static EMPTY: std::sync::LazyLock<Payload> = std::sync::LazyLock::new(Payload::new);

pub(super) fn registry() -> Registry {
    Registry::bundled_for_tests()
}

pub(super) fn device(model_id: &str) -> DeviceRecord {
    DeviceRecord {
        id: 2,
        device_type: DeviceType::Router,
        ieee_addr: protocol::types::Ieee(0x00158d0001234567),
        nwk_addr: 0x1234,
        model_id: Some(model_id.into()),
        ..Default::default()
    }
}

/// A report from endpoint 1, each with the next transaction number of the test (1, 2, ..; as a
/// device sends them, so converters that skip repeated transactions see each as new).
pub(super) fn msg(cluster: &str, msg_type: &str, data: Json) -> ZclMessage {
    thread_local! {
        // libtest runs each test on a thread of its own
        static TSN: std::cell::Cell<u8> = const { std::cell::Cell::new(1) };
    }
    let tsn = TSN.with(|t| t.replace(t.get().wrapping_add(1)));
    ZclMessage {
        cluster: cluster.into(),
        msg_type: msg_type.parse().expect("message type"),
        endpoint: 1,
        data: data.as_object().cloned().unwrap_or_default(),
        linkquality: 100,
        tsn,
        raw: vec![],
        group_id: 0,
    }
}

pub(super) fn convert(reg: &Registry, def: &Definition, dev: &DeviceRecord, m: ZclMessage) -> Json {
    let dev = &Arc::new(dev.test_copy());
    let meta = Meta::new(def, dev, reg.store(), &EMPTY, &EMPTY);
    Json::Object(reg.convert_from_zigbee(def, &m, &meta))
}

/// [`convert`] with these device options.
pub(super) fn convert_with(
    reg: &Registry,
    def: &Definition,
    dev: &DeviceRecord,
    options: Json,
    m: ZclMessage,
) -> Json {
    let options = data(options);
    let dev = Arc::new(dev.test_copy());
    let meta = Meta::new(def, &dev, reg.store(), &options, &EMPTY);
    Json::Object(reg.convert_from_zigbee(def, &m, &meta))
}

/// [`convert`] in this device state.
pub(super) fn convert_in(
    reg: &Registry,
    def: &Definition,
    dev: &DeviceRecord,
    state: Json,
    m: ZclMessage,
) -> Json {
    let state = data(state);
    let dev = Arc::new(dev.test_copy());
    let meta = Meta::new(def, &dev, reg.store(), &EMPTY, &state);
    Json::Object(reg.convert_from_zigbee(def, &m, &meta))
}

/// `dev` with endpoint 1 caching these attributes of `cluster` (divisors, multipliers).
pub(super) fn cached(mut dev: DeviceRecord, cluster: &str, attributes: Json) -> DeviceRecord {
    dev.ep_list = vec![1];
    dev.endpoint_mut(1)
        .cache_attributes(cluster, attributes.as_object().expect("attributes"));
    dev
}

pub(super) fn tuya_device(model_id: &str, manufacturer: &str) -> DeviceRecord {
    DeviceRecord {
        manuf_name: Some(manufacturer.into()),
        ..device(model_id)
    }
}

pub(super) fn names(list: &Json) -> Vec<&str> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|e| {
            e.get("name")
                .and_then(Json::as_str)
                .unwrap_or_else(|| e["type"].as_str().unwrap())
        })
        .collect()
}

pub(super) fn native_read(cluster: &str, attrs: &[&str]) -> Action {
    Action::Zcl(ZclAction::Read {
        endpoint: None,
        cluster: cluster.into(),
        attributes: attrs.iter().map(ToString::to_string).collect(),
        manufacturer_code: None,
        disable_response: false,
    })
}

pub(super) fn data(j: Json) -> Payload {
    j.as_object().cloned().unwrap()
}

pub(super) fn set_with(
    reg: &Registry,
    def: &Definition,
    dev: &DeviceRecord,
    state: Json,
    message: Json,
    key: &str,
) -> anyhow::Result<SetResult> {
    let (state, message) = (data(state), data(message));
    let dev = &Arc::new(dev.test_copy());
    let meta = Meta::new(def, dev, reg.store(), &EMPTY, &state).for_set(&message);
    let value = message[key].clone();
    let index = reg.find_converter(def, key).expect("converter");
    Ok(reg.run_set(def, index, key, &value, &meta)?)
}

/// The result of the continuation of `action` (an [`Action::ReadThen`]) with `values` read
/// (`{}`: the read failed), for `dev` in `state`.
pub(super) fn continue_with(
    reg: &Registry,
    def: &Definition,
    dev: &DeviceRecord,
    state: Json,
    action: &Action,
    values: Json,
) -> anyhow::Result<SetResult> {
    resume(reg, def, dev, &data(state), action, &data(values))
}

/// [`continue_with`] for a device (not a group) with typed values.
pub(super) fn resume(
    reg: &Registry,
    def: &Definition,
    dev: &DeviceRecord,
    state: &Payload,
    action: &Action,
    values: &Payload,
) -> anyhow::Result<SetResult> {
    resume_in(reg, def, dev, state, action, values, Situation::default())
}

/// What a continuation runs for besides the device: a group (with `dev` its member), after a
/// read that failed.
#[derive(Clone, Copy, Default)]
pub(super) struct Situation<'a> {
    pub(super) group: Option<u16>,
    pub(super) error: Option<&'a str>,
    pub(super) status: Option<u8>,
}

/// [`resume`] in a [`Situation`].
pub(super) fn resume_in(
    reg: &Registry,
    def: &Definition,
    dev: &DeviceRecord,
    state: &Payload,
    action: &Action,
    values: &Payload,
    situation: Situation,
) -> anyhow::Result<SetResult> {
    let Action::ReadThen(r) = action else {
        panic!("not a ReadThen: {action:?}");
    };
    let dev = Arc::new(dev.test_copy());
    let meta = Meta::new(def, &dev, reg.store(), &EMPTY, state);
    (r.then.0)(&ContinuationCx {
        values,
        meta: &meta,
        clusters: def.clusters(),
        group: situation.group,
        endpoint: r.read_endpoint(),
        error: situation.error,
        status: situation.status,
        coordinator: protocol::types::Ieee(0x0012_4b00_1122_3344),
    })
}

/// Whether `action` is computed when it runs ([`Action::for_device`]).
pub(super) fn is_for_device(action: &Action) -> bool {
    matches!(action, Action::ReadThen(r) if r.read.is_none())
}

/// The actions an [`Action::for_device`] computes for `dev` in `state`.
pub(super) fn device_actions(
    reg: &Registry,
    def: &Definition,
    dev: &DeviceRecord,
    state: &Payload,
    action: &Action,
) -> Vec<Action> {
    assert!(is_for_device(action), "not a device step: {action:?}");
    resume(reg, def, dev, state, action, &Payload::new())
        .expect("device step")
        .actions
}

/// Configure steps with the per endpoint loops (`ForEachEndpoint`) unrolled.
pub(super) fn flat_configure(def: &Definition) -> Vec<Action> {
    fn flat(a: &Action, out: &mut Vec<Action>) {
        match a {
            Action::ForEachEndpoint { actions, .. } => {
                for a in actions {
                    flat(a, out);
                }
            }
            other => out.push(other.clone()),
        }
    }
    let mut out = vec![];
    for a in &def.configure {
        flat(a, &mut out);
    }
    out
}

pub(super) fn def_of(reg: &Registry, dev: &DeviceRecord, model: &str) -> Arc<Definition> {
    let def = reg.find_device(dev).expect("definition");
    assert_eq!(def.model, model);
    def
}

pub(super) fn raw_msg(cluster: &str, raw: &[u8]) -> ZclMessage {
    ZclMessage {
        raw: raw.to_vec(),
        ..msg(cluster, "raw", serde_json::json!({}))
    }
}

pub(super) fn write_of(a: &Action) -> (&str, &(String, Option<u8>, Json), Option<u16>) {
    match a {
        Action::Zcl(ZclAction::Write {
            cluster,
            attributes,
            manufacturer_code,
            ..
        }) => (cluster.as_str(), &attributes[0], *manufacturer_code),
        other => panic!("not a write: {other:?}"),
    }
}

/// `(cluster, command ID, payload)` of a command as it is sent ([`wire`]); the payload is leaked,
/// so the tests compare it with slices (a test process is short lived).
pub(super) fn command_of(a: &Action) -> (&str, u8, &'static [u8]) {
    match a {
        Action::Zcl(ZclAction::Command(c)) => {
            let (id, payload) = wire(c);
            (c.cluster.as_str(), id, payload.leak())
        }
        other => panic!("not a command: {other:?}"),
    }
}

/// [`command_of`] with the definition's custom clusters (commands that `tuya::base()` adds).
pub(super) fn command_in<'a>(def: &Definition, a: &'a Action) -> (&'a str, u8, &'static [u8]) {
    match a {
        Action::Zcl(ZclAction::Command(c)) => {
            let (id, payload) = wire_in(def.clusters(), c);
            (c.cluster.as_str(), id, payload.leak())
        }
        other => panic!("not a command: {other:?}"),
    }
}

/// The command's ID and payload as they are sent ([`ZclCommand::encode`] with herdsman's
/// table: a command by name is encoded).
pub(super) fn wire(c: &ZclCommand) -> (u8, Vec<u8>) {
    wire_in(protocol::zcl::Clusters::default(), c)
}

fn wire_in(clusters: protocol::zcl::Clusters<'_>, c: &ZclCommand) -> (u8, Vec<u8>) {
    frame_of(clusters, c).expect("encodes")
}

fn frame_of(
    clusters: protocol::zcl::Clusters<'_>,
    c: &ZclCommand,
) -> anyhow::Result<(u8, Vec<u8>)> {
    let cluster = clusters.resolve_cluster(&c.cluster).unwrap_or_default();
    let (id, payload, _) = c.encode(&clusters, cluster)?;
    Ok((id, payload))
}

/// A command's frame for comparing it with herdsman's: `[id, payload]`, or the error encoding
/// it throws (herdsman's recordings take the command before it is encoded, so a value outside
/// its type, which Node refuses when the frame is written, fails on both sides).
pub(super) fn frame(clusters: protocol::zcl::Clusters<'_>, c: &ZclCommand) -> Json {
    match frame_of(clusters, c) {
        Ok(frame) => serde_json::json!(frame),
        Err(e) => serde_json::json!({ "error": e.to_string() }),
    }
}

/// A Shelly device with its own IEEE address (the duplicate-message store is process wide).
pub(super) fn shelly_device(model_id: &str, ieee: &str) -> DeviceRecord {
    DeviceRecord {
        ieee_addr: ieee.parse().unwrap(),
        manuf_name: Some("Shelly".into()),
        ..device(model_id)
    }
}

pub(super) fn cmd(cluster: &str, msg_type: &str, endpoint: u8, tsn: u8, data: Json) -> ZclMessage {
    ZclMessage {
        endpoint,
        tsn,
        ..msg(cluster, msg_type, data)
    }
}

/// The inner ZCL action of a Shelly action (endpoint 239, profile 0xC001).
pub(super) fn shelly_zcl(a: &Action) -> &ZclAction {
    let a = match a {
        Action::Optional(inner) => inner,
        other => other,
    };
    match a {
        Action::WithOptions { options, action } => {
            assert_eq!(options.profile, Some(0xc001));
            action
        }
        other => panic!("not a Shelly profile action: {other:?}"),
    }
}

/// A device with these endpoints (`(id, input clusters, output clusters)`).
pub(super) fn with_endpoints(
    mut dev: DeviceRecord,
    endpoints: &[(u8, &[u16], &[u16])],
) -> DeviceRecord {
    dev.ep_list = endpoints.iter().map(|e| e.0).collect();
    for (id, input, output) in endpoints {
        let ep = dev.endpoint_mut(*id);
        ep.in_cluster_list = input.to_vec();
        ep.out_cluster_list = output.to_vec();
    }
    dev
}

/// zigbee2mqtt's publish.ts for one key: route, `convertSet` with `meta.endpoint_name`, actions
/// sent to the addressed endpoint and the optimistic state with the endpoint name.
fn set_routed(
    reg: &Registry,
    def: &Definition,
    dev: &DeviceRecord,
    topic_endpoint: Option<&str>,
    key: &str,
    value: Json,
) -> anyhow::Result<(Vec<Action>, Payload)> {
    let message = data(serde_json::json!({ key: value }));
    let (r, routed) = set_routed_with(
        reg,
        def,
        dev,
        topic_endpoint,
        &Payload::new(),
        &message,
        key,
    )?;
    let actions = r
        .actions
        .into_iter()
        .map(|a| match routed.endpoint {
            Some(ep) => a.with_default_endpoint(ep),
            None => a,
        })
        .collect();
    let state = match &routed.endpoint_name {
        Some(n) => r
            .state
            .into_iter()
            .map(|(k, v)| (format!("{k}_{n}"), v))
            .collect(),
        None => r.state,
    };
    Ok((actions, state))
}

/// [`set_routed`] with the cached `state` and the whole `message`: the converter's own result
/// (actions without the endpoint, state without the endpoint suffix) and the route.
pub(super) fn set_routed_with(
    reg: &Registry,
    def: &Definition,
    dev: &DeviceRecord,
    topic_endpoint: Option<&str>,
    state: &Payload,
    message: &Payload,
    key: &str,
) -> anyhow::Result<(SetResult, Routed)> {
    let routed = reg.route(def, dev, topic_endpoint, key)?;
    let index = routed
        .converter
        .ok_or_else(|| anyhow::anyhow!("no converter handles '{}'", routed.key))?;
    let message = Registry::strip_endpoint(message, routed.endpoint_name.as_deref());
    let dev = &Arc::new(dev.test_copy());
    let meta = Meta::new(def, dev, reg.store(), &EMPTY, state)
        .for_set(&message)
        .with_endpoint(routed.endpoint_name.as_deref());
    let value = message.get(&routed.key).cloned().unwrap_or(Json::Null);
    let r = reg.run_set(def, index, &routed.key, &value, &meta)?;
    Ok((r, routed))
}

/// A temporary definitions directory with the given scripts.
pub(super) fn scripts_dir(name: &str, files: &[(&str, &str)]) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("z2m-rs-test-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for (file, content) in files {
        let path = dir.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }
    dir
}
