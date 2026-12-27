//! Hand ports of herdsman's converters, checked against fixtures: what herdsman-converters
//! 26.139.0 publishes and sends for the messages and `/set`s of `fixtures/<name>.spec.json`
//! (`legacy_c2c`: the legacy Tuya converters; `inline_c4`: Tuya value converters written in a
//! definition; `thermostats`: the vendors' thermostats and sensors of batch D1; `bosch`;
//! `hue_ikea`: Philips Hue switches and sensors, IKEA remotes, motion sensor and air purifier;
//! `aqara`: the devices of batch D2c; `aqara_classic`: Aqara locks, sensors, detectors, cubes and
//! wall switches, whose converters are native; `tuya_led`: the Tuya LED controllers;
//! `sunricher`: the Sunricher remotes, sensors and thermostats of batch D2f; `d2g`: the
//! vendors of batch D2g; `script_helpers`: the scripts using `get_key`, `js_text`, `js_int` and
//! the regular expressions).
//! Regenerate one with
//! `node .claude/skills/migrate-converter/scripts/js/converter-fixture.js
//! crates/devices/src/tests/fixtures/<name>.spec.json --out
//! crates/devices/src/tests/fixtures/<name>.json`.

use model::database::BindTarget;
use protocol::js;
use protocol::types::Ieee;
use serde_json::{Map, Value as Json, json};

use super::*;
use crate::{Answer, CommandKey, CommandPayload, ConvertError, ZclCommand, ZclOptions};

/// A message of the fixture: a manuSpecificTuya report of `dps` (a `commandDataReport` unless it
/// names another type), or `data` of a cluster, a message of `default_type` unless it names one
/// (`commandDataReport` in `converter-fixture.js`, `attributeReport` in its steps).
pub(super) fn message_of(m: &Json, default_type: &str) -> ZclMessage {
    let cluster = m["cluster"].as_str().unwrap_or("manuSpecificTuya");
    let default_type = if m["dps"].is_array() {
        "commandDataReport"
    } else {
        default_type
    };
    let msg_type = m["type"].as_str().unwrap_or(default_type);
    let data = match m["dps"].as_array() {
        Some(dps) => {
            let dps: Vec<Json> = (dps.iter())
                .map(|d| json!({"dp": d[0], "datatype": d[1], "data": d[2]}))
                .collect();
            json!({"seq": 1, "dpValues": dps})
        }
        None if msg_type == "raw" => json!({"raw": m["frame"]}),
        None => m["data"].clone(),
    };
    ZclMessage {
        endpoint: m["endpoint"]
            .as_u64()
            .map_or(1, |e| u8::try_from(e).unwrap()),
        group_id: m["group_id"]
            .as_u64()
            .map_or(0, |g| u16::try_from(g).unwrap()),
        raw: serde_json::from_value(m["frame"].clone()).unwrap_or_default(),
        ..msg(cluster, msg_type, data)
    }
}

/// `[dp, datatype, [bytes]]` of each datapoint after the sequence number.
fn datapoints(mut frame: &[u8]) -> Vec<Json> {
    let mut dps = vec![];
    while frame.len() >= 4 {
        let len = usize::from(u16::from_be_bytes([frame[2], frame[3]]));
        dps.push(json!([frame[0], frame[1], frame[4..4 + len]]));
        frame = &frame[4 + len..];
    }
    dps
}

/// An action as the fixture writes what herdsman sent.
/// A bind or unbind as the recorder writes it: a group as `group`, an endpoint other than 1 as
/// `target`, a device other than the coordinator (`Ieee(0)`) as `ieee`.
fn bind_json(verb: &str, cluster: &str, to: Option<&BindTarget>) -> Json {
    // a cluster herdsman's converter gave by ID is a number there
    let cluster = cluster
        .parse::<u16>()
        .map_or_else(|_| json!(cluster), |id| json!(id));
    let mut out = json!({ verb: cluster });
    match to {
        Some(BindTarget::Endpoint { ieee, endpoint }) => {
            if *endpoint != 1 {
                out["target"] = json!(endpoint);
            }
            if ieee.0 != 0 {
                out["ieee"] = json!(ieee);
            }
        }
        Some(BindTarget::Group { id }) => out["group"] = json!(id),
        None => {}
    }
    out
}

pub(super) fn action_json(def: &Definition, a: &Action, with_seq: bool) -> Json {
    match a {
        Action::Zcl(ZclAction::Command(c)) if c.cluster == "manuSpecificTuya" => {
            let (_, id, payload) = command_in(def, a);
            let name = match id {
                0x00 => "dataRequest",
                0x03 => "dataQuery",
                0x04 => "sendData",
                // `tuyaFirmwareId`: its parameter is the sequence number
                0x10 if payload.len() == 2 => {
                    let seq = u16::from_le_bytes([payload[0], payload[1]]);
                    return json!({"command": c.cluster, "name": "mcuVersionRequest", "payload": {"seq": seq}});
                }
                other => return json!({"unexpected": format!("Tuya command {other}")}),
            };
            let mut out = json!({"command": c.cluster, "name": name});
            if matches!(
                c.payload,
                CommandPayload::Bytes(_) | CommandPayload::Params(_)
            ) && !payload.is_empty()
            {
                out["dps"] = Json::Array(datapoints(&payload[2..]));
                if with_seq {
                    out["seq"] = json!(u16::from_le_bytes([payload[0], payload[1]]));
                }
            }
            if c.disable_default_response {
                out["options"] = json!({"disableDefaultResponse": true});
            }
            out
        }
        Action::Zcl(ZclAction::Write {
            cluster,
            attributes,
            manufacturer_code,
            disable_response,
            ..
        }) => {
            let mut out = json!({"write": cluster, "attributes": attribute_values(attributes)});
            if let Some(code) = manufacturer_code {
                out["options"]["manufacturerCode"] = json!(code);
            }
            if *disable_response {
                out["options"]["disableResponse"] = json!(true);
            }
            out
        }
        Action::Zcl(ZclAction::Response {
            cluster,
            answer:
                Answer::ReadResponse {
                    tsn,
                    attributes,
                    manufacturer_code,
                },
            ..
        }) => {
            let mut out = json!({"read_response": cluster, "tsn": tsn,
                                 "attributes": attribute_values(attributes)});
            if let Some(code) = manufacturer_code {
                out["options"]["manufacturerCode"] = json!(code);
            }
            out
        }
        Action::Zcl(ZclAction::Read {
            cluster,
            attributes,
            manufacturer_code,
            ..
        }) => {
            // a cluster herdsman's converter gave by ID is a number there
            let cluster = cluster
                .parse::<u16>()
                .map_or_else(|_| json!(cluster), |id| json!(id));
            let mut out = json!({"read": cluster, "attributes": attributes});
            if let Some(code) = manufacturer_code {
                out["options"] = json!({"manufacturerCode": code});
            }
            out
        }
        Action::Zcl(ZclAction::Command(c)) => {
            let mut out = json!({"command": c.cluster, "frame": frame(def.clusters(), c)});
            let mut options = Map::new();
            if let Some(code) = c.manufacturer_code {
                options.insert("manufacturerCode".into(), json!(code));
            }
            if c.disable_response {
                options.insert("disableResponse".into(), json!(true));
            }
            if c.disable_default_response {
                options.insert("disableDefaultResponse".into(), json!(true));
            }
            if !options.is_empty() {
                out["options"] = Json::Object(options);
            }
            out
        }
        Action::Zcl(ZclAction::Response {
            cluster,
            answer: Answer::Command {
                command, payload, ..
            },
            ..
        }) => json!({"response": cluster, "name": command, "payload": payload}),
        Action::Zcl(ZclAction::Bind { cluster, to, .. }) => bind_json("bind", cluster, to.as_ref()),
        Action::Zcl(ZclAction::Unbind { cluster, to, .. }) => {
            bind_json("unbind", cluster, to.as_ref())
        }
        Action::Zcl(ZclAction::WriteStructured {
            cluster,
            records,
            manufacturer_code,
            disable_response,
            ..
        }) => {
            let clusters = def.clusters();
            let id = clusters.resolve_cluster(cluster);
            let records: Vec<Json> = (records.iter())
                .map(|r| {
                    let attribute = id.and_then(|id| clusters.resolve_attribute(id, &r.attribute));
                    let selector = r.selector.as_ref().map(|s| {
                        let mut selector = vec![u16::from(s.indicator.id())];
                        selector.extend(&s.indexes);
                        selector
                    });
                    let mut record = json!({
                        "attrId": attribute.map(|(id, ..)| id),
                        "selector": selector,
                        "elementData": r.value,
                    });
                    // herdsman's `undefined` is no key
                    if let Some(t) = r.data_type {
                        record["dataType"] = json!(t);
                    }
                    record
                })
                .collect();
            let mut out = json!({"write_structured": cluster, "records": records});
            if let Some(code) = manufacturer_code {
                out["options"]["manufacturerCode"] = json!(code);
            }
            if *disable_response {
                out["options"]["disableResponse"] = json!(true);
            }
            out
        }
        Action::Zcl(ZclAction::Report {
            cluster,
            attributes,
            ..
        }) => {
            // an attribute with its data type as herdsman's `{value, type}`
            let values: Map<String, Json> = (attributes.iter())
                .map(|(name, data_type, value)| {
                    let value = match data_type {
                        Some(t) => json!({"value": value, "type": t}),
                        None => value.clone(),
                    };
                    (name.clone(), value)
                })
                .collect();
            json!({"send_report": cluster, "attributes": values})
        }
        Action::RecordBinding {
            cluster, target, ..
        } => match target {
            BindTarget::Endpoint { endpoint, .. } => {
                json!({"record_binding": cluster, "target": endpoint})
            }
            BindTarget::Group { id } => json!({"record_binding": cluster, "group": id}),
        },
        Action::Zcl(ZclAction::ConfigureReporting {
            cluster,
            items,
            manufacturer_code,
            ..
        }) => {
            // an attribute of herdsman's clusters given by its ID (`{ID: 0, type}`) as herdsman's
            // recorder names it
            let standard = protocol::zcl::resolve_cluster(cluster);
            let name = |attribute: &str| match (attribute.parse(), standard) {
                (Ok(id), Some(c)) => protocol::zcl::attribute_name(c, id),
                _ => attribute.to_string(),
            };
            let items: Vec<Json> = (items.iter())
                .map(|i| json!([name(&i.attribute), i.min, i.max, i.change]))
                .collect();
            let mut out = json!({"report": cluster, "items": items});
            if let Some(code) = manufacturer_code {
                out["options"] = json!({"manufacturerCode": code});
            }
            out
        }
        Action::Zcl(ZclAction::ReadReportingConfig {
            cluster,
            attributes,
            ..
        }) => json!({"read_reporting_config": cluster, "attributes": attributes}),
        Action::WithOptions { options, action } => with_options(
            action_json(def, &Action::Zcl((**action).clone()), with_seq),
            options,
        ),
        Action::Optional(action) => action_json(def, action, with_seq),
        Action::PublishState(payload) => json!({"publish": payload}),
        Action::Interview { ignore_cache } => json!({"interview": ignore_cache}),
        Action::Fail(message) => json!({ "fail": message }),
        other => json!({"unexpected": format!("{other:?}")}),
    }
}

fn with_options(mut action: Json, options: &ZclOptions) -> Json {
    if options.no_manufacturer_code {
        action["options"]["manufacturerCode"] = Json::Null;
    }
    if let Some(policy) = options.send_policy {
        action["options"]["sendPolicy"] = json!(policy.as_str());
    }
    if let Some(profile) = options.profile {
        action["options"]["profileId"] = json!(profile);
    }
    if let Some(endpoint) = options.src_endpoint {
        action["options"]["srcEndpoint"] = json!(endpoint);
    }
    if options.default_response {
        action["options"]["disableDefaultResponse"] = json!(false);
    }
    if options.write_undivided {
        action["options"]["writeUndiv"] = json!(true);
    }
    if let Some(ms) = options.timeout_ms {
        action["options"]["timeout"] = json!(ms);
    }
    if options.disable_recovery {
        action["options"]["disableRecovery"] = json!(true);
    }
    if let Some(tsn) = options.tsn {
        action["options"]["transactionSequenceNumber"] = json!(tsn);
    }
    if options.reserved_bits != 0 {
        action["options"]["reservedBits"] = json!(options.reserved_bits);
    }
    if let Some(server_to_client) = options.server_to_client {
        action["options"]["direction"] = json!(u8::from(server_to_client));
    }
    action
}

/// The attributes of a write or a read response as herdsman's `{name: value}`, one given by
/// number as `{value, type}` (without a type herdsman's `{value}`).
fn attribute_values(attributes: &[(String, Option<u8>, Json)]) -> Map<String, Json> {
    (attributes.iter())
        .map(|(name, data_type, value)| {
            let v = match data_type {
                _ if name.parse::<u16>().is_err() => value.clone(),
                Some(t) => json!({"value": value, "type": t}),
                None => json!({"value": value}),
            };
            (name.clone(), v)
        })
        .collect()
}

/// What herdsman sent, as [`action_json`] gives it: a command's payload encoded, and the
/// options that don't change the frame (they are herdsman's default, or the definition's
/// `meta.disableDefaultResponse`, which the core adds) left out.
fn comparable_action(def: &Definition, action: &Json) -> Json {
    let mut action = action.clone();
    // attributes read by their ID
    if action.get("read").is_some() {
        for attribute in action["attributes"].as_array_mut().into_iter().flatten() {
            if attribute.is_number() {
                *attribute = json!(attribute.to_string());
            }
        }
    }
    // a read or write of a cluster by its ID (a number in herdsman's, text in a script's)
    for key in ["read", "write"] {
        let id = match &action[key] {
            Json::Number(n) => n.as_u64().and_then(|n| u16::try_from(n).ok()),
            Json::String(s) => s.parse().ok(),
            _ => None,
        };
        if let Some(id) = id {
            action[key] = json!(def.clusters().cluster_name(id));
        }
    }
    // `{value: ["1"], type: 0x20}`: Node writes the number the list converts to
    for attribute in (action.get_mut("attributes").and_then(Json::as_object_mut))
        .into_iter()
        .flat_map(Map::values_mut)
    {
        let numeric = attribute["type"]
            .as_u64()
            .is_some_and(|t| (0x20..=0x3a).contains(&t));
        if numeric && attribute["value"].is_array() {
            attribute["value"] = number_json(js::number(&attribute["value"]));
        }
    }
    let write = action.get("command").is_none();
    let read_response = action.get("read_response").is_some();
    if let Some(Json::Object(options)) = action.get_mut("options") {
        if write || def.flags.disable_default_response {
            options.retain(|k, v| k != "disableDefaultResponse" || *v != json!(true));
        }
        options.retain(|k, v| k != "disableResponse" || *v != json!(false));
        // herdsman never waits for a read response
        if read_response {
            options.remove("disableResponse");
        }
        // what herdsman's `command` does with these values is what it does without them
        // (Wiren Board passes the defaults of a frame)
        options.retain(|k, v| {
            let default = match k.as_str() {
                "frameType" | "reservedBits" | "direction" => json!(0),
                "writeUndiv" => json!(false),
                "transactionSequenceNumber" => Json::Null,
                _ => return true,
            };
            *v != default
        });
        if options.is_empty() {
            action.as_object_mut().unwrap().remove("options");
        }
    }
    let (Some(cluster), Some(payload)) = (action["command"].as_str(), action.get("payload")) else {
        return action;
    };
    // a command herdsman's caller gives by its ID (`sprut.sendCommand`) or by its name
    let name = CommandKey::of_json(&action["name"]);
    // NaN, which is `null` in the fixture, is written as 0
    let mut payload = payload.clone();
    for value in payload
        .as_object_mut()
        .into_iter()
        .flat_map(Map::values_mut)
    {
        if value.is_null() {
            *value = json!(0);
        }
    }
    let command = ZclCommand::with(cluster, name, CommandPayload::Params(data(payload)));
    let mut out = json!({"command": cluster, "frame": frame(def.clusters(), &command)});
    for key in ["options", "endpoint"] {
        if let Some(value) = action.get(key) {
            out[key] = value.clone();
        }
    }
    out
}

/// A result with its actions as [`comparable_action`].
/// The actions as they run: a command that doesn't encode (herdsman's recording takes it before
/// Node refuses a value of its frame) fails there, and nothing after it is sent.
fn comparable(def: &Definition, result: &Json) -> Json {
    let mut result = result.clone();
    if let Some(actions) = result.get_mut("actions").and_then(Json::as_array_mut) {
        for action in actions.iter_mut() {
            *action = comparable_action(def, action);
            if let Some(error) = action["frame"]["error"].as_str() {
                *action = json!({ "fail": error });
            }
        }
        if let Some(end) = actions.iter().position(|a| a.get("fail").is_some()) {
            actions.truncate(end + 1);
        }
    }
    result
}

/// Every number as JavaScript has it (`2050.0` is `2050`), to 15 digits: `serde_json` reads the
/// fixture's to the last but one bit. A `BigInt` is exact.
fn js_numbers(v: &Json) -> Json {
    match v {
        Json::Number(n) if n.as_u64().is_some_and(|n| n > 1 << 53) => v.clone(),
        Json::Number(n) => (n.as_f64())
            .and_then(|n| format!("{n:.14e}").parse().ok())
            .map_or(v.clone(), number_json),
        Json::Array(a) => a.iter().map(js_numbers).collect(),
        Json::Object(o) => o.iter().map(|(k, v)| (k.clone(), js_numbers(v))).collect(),
        _ => v.clone(),
    }
}

fn run_get(reg: &Registry, def: &Definition, dev: &DeviceRecord, g: &Json) -> Json {
    let key = g["key"].as_str().expect("key");
    let message = data(json!({ key: "" }));
    let state = data(g.get("state").cloned().unwrap_or_else(|| json!({})));
    let dev = &Arc::new(dev.test_copy());
    let meta = Meta::new(def, dev, reg.store(), &EMPTY, &state)
        .for_set(&message)
        .with_endpoint(g["endpoint_name"].as_str());
    match reg.convert_get(def, key, &meta) {
        Ok(actions) => {
            let actions: Vec<Json> = (actions.iter())
                .map(|a| action_json(def, a, false))
                .collect();
            json!({ "actions": actions })
        }
        Err(e) => convert_error(key, &e),
    }
}

/// The fixture's text for a key without a converter (or without its `convertSet` /
/// `convertGet`), else the error's.
fn convert_error(key: &str, e: &ConvertError) -> Json {
    match e {
        ConvertError::NoConverter | ConvertError::NoConvert(_) => {
            json!({"error": format!("no converter for '{key}'")})
        }
        e => json!({"error": format!("{e:#}")}),
    }
}

/// The fixture with its `BigInt`s (`{"bigint": "123"}`) as numbers.
pub(super) fn big_ints(v: Json) -> Json {
    match v {
        Json::Object(o) => match o.get("bigint").and_then(Json::as_str) {
            Some(n) => json!(n.parse::<u64>().expect("bigint")),
            None => o.into_iter().map(|(k, v)| (k, big_ints(v))).collect(),
        },
        Json::Array(a) => a.into_iter().map(big_ints).collect(),
        v => v,
    }
}

/// Whether `got` is what herdsman gave (a script's error keeps Rhai's wrapper around herdsman's
/// message).
pub(super) fn same(def: &Definition, got: &Json, expected: &Json) -> bool {
    match (got["error"].as_str(), expected["error"].as_str()) {
        (Some(got), Some(expected)) => got.contains(expected),
        _ => js_numbers(&comparable(def, got)) == js_numbers(&comparable(def, expected)),
    }
}

fn run_set(reg: &Registry, def: &Definition, dev: &DeviceRecord, s: &Json) -> Json {
    let key = s["key"].as_str().expect("key");
    let value = s["value"].clone();
    let state = data(s.get("state").cloned().unwrap_or_else(|| json!({})));
    let options = data(s.get("options").cloned().unwrap_or_else(|| json!({})));
    let message = match s.get("message") {
        Some(message) => data(message.clone()),
        None => data(json!({ key: value.clone() })),
    };
    let dev = &Arc::new(device_of(dev, s));
    let meta = Meta::new(def, dev, reg.store(), &options, &state)
        .for_set(&message)
        .with_endpoint(s["endpoint_name"].as_str());
    let Some(index) = reg.find_converter_on(def, key, s["endpoint_name"].as_str()) else {
        return convert_error(key, &ConvertError::NoConverter);
    };
    let mut sent = Sent {
        with_seq: s["seq"] == json!(true),
        reads: s["reads"].as_array().cloned().unwrap_or_default().into(),
        actions: vec![],
        state: Payload::new(),
    };
    let result = match reg.run_set(def, index, key, &value, &meta) {
        Ok(r) => sent.run(def, &meta.meta, r),
        Err(e) => return convert_error(key, &e),
    };
    match result {
        Ok(()) => json!({"state": Json::Object(sent.state), "actions": sent.actions}),
        Err(e) => json!({"error": format!("{e:#}")}),
    }
}

/// What a `/set` sent and returned, its reads answered by the set's `reads`.
#[derive(Default)]
struct Sent {
    with_seq: bool,
    reads: std::collections::VecDeque<Json>,
    actions: Vec<Json>,
    state: Payload,
}

impl Sent {
    fn run(&mut self, def: &Definition, meta: &Meta, r: SetResult) -> anyhow::Result<()> {
        self.state.extend(r.state);
        for a in &r.actions {
            match a {
                // pauses, timers and what is sent later aren't in the fixture
                Action::Wait { .. }
                | Action::Timer { .. }
                | Action::CancelTimers { .. }
                | Action::Delayed { .. } => {}
                // nor is what changes the device record
                Action::SetDeviceField { .. } | Action::ExposesChanged => {}
                // everything succeeds
                Action::Try { actions, .. } => {
                    let result = SetResult {
                        actions: actions.clone(),
                        state: Payload::new(),
                    };
                    self.run(def, meta, result)?;
                }
                Action::Serialized { actions, .. } => {
                    let result = SetResult {
                        actions: actions.clone(),
                        state: Payload::new(),
                    };
                    self.run(def, meta, result)?;
                }
                Action::ReadThen(then) => self.read_then(def, meta, then)?,
                a => self.actions.push(action_json(def, a, self.with_seq)),
            }
        }
        Ok(())
    }

    fn read_then(&mut self, def: &Definition, meta: &Meta, r: &ReadThen) -> anyhow::Result<()> {
        let mut values = json!({});
        if let Some(read) = &r.read {
            let read = Action::Zcl(read.clone());
            self.actions.push(action_json(def, &read, self.with_seq));
            values = self.reads.pop_front().unwrap_or(values);
        }
        let error = values.is_null().then_some("read failed");
        if error.is_some() {
            anyhow::ensure!(r.on_failure == ReadFailure::Continue, "read failed");
            values = json!({});
        }
        let result = (r.then.0)(&ContinuationCx {
            values: &data(values),
            meta,
            clusters: def.clusters(),
            group: None,
            endpoint: r.read_endpoint(),
            error,
            status: None,
            coordinator: Ieee(0),
        })?;
        self.run(def, meta, result)
    }
}

/// The device with the `device_meta` of the message or set (herdsman's `device.meta`).
fn device_of(dev: &DeviceRecord, m: &Json) -> DeviceRecord {
    let mut dev = dev.test_copy();
    if let Some(Json::Object(meta)) = m.get("device_meta") {
        dev.meta.extend(meta.clone());
    }
    dev
}

/// What the message publishes: the converters' payload over the responders' `publish_before`.
fn received(reg: &Registry, def: &Definition, msg: &ZclMessage, meta: &Meta) -> Payload {
    let payload = reg.convert_from_zigbee(def, msg, meta);
    let mut all = Payload::new();
    // what is sent isn't in the fixture, but may change what the converters keep
    let mut sent = Sent::default();
    for a in reg.respond(def, msg, meta) {
        if let Action::PublishBefore(p) = a {
            all.extend(p);
        } else {
            let result = SetResult {
                actions: vec![a],
                state: Payload::new(),
            };
            // as when the device doesn't answer a read
            let _ = sent.run(def, meta, result);
        }
    }
    all.extend(payload);
    all
}

#[test]
fn legacy_converters_match_herdsman() {
    replay(include_str!("fixtures/legacy_c2c.json"));
}

#[test]
fn inline_value_converters_match_herdsman() {
    replay(include_str!("fixtures/inline_c4.json"));
}

/// Every message and set of the fixture gives what herdsman gave.
fn replay(fixture: &str) {
    let reg = registry();
    let fixture: Vec<Json> = serde_json::from_str(fixture).expect("fixture");
    let fixture: Vec<Json> = fixture.into_iter().map(big_ints).collect();
    let mut failures = vec![];
    for device in &fixture {
        let model = device["model"].as_str().unwrap();
        let mut dev = DeviceRecord {
            date_code: device["date_code"].as_str().map(Into::into),
            ..tuya_device(
                device["model_id"].as_str().unwrap(),
                device["manufacturer"].as_str().unwrap_or_default(),
            )
        };
        // herdsman's side answers `supportsInputCluster` with true for every cluster
        for cluster in device["input_clusters"].as_array().into_iter().flatten() {
            let cluster = u16::try_from(cluster.as_u64().unwrap()).unwrap();
            dev.ep_list = vec![1];
            dev.endpoint_mut(1).in_cluster_list.push(cluster);
        }
        let def = reg.find_device(&dev).expect(model);
        assert_eq!(def.model, model);
        for m in device["messages"].as_array().into_iter().flatten() {
            let state = data(m.get("state").cloned().unwrap_or_else(|| json!({})));
            let options = data(m.get("options").cloned().unwrap_or_else(|| json!({})));
            let msg = message_of(m, "commandDataReport");
            let mut dev = device_of(&dev, m);
            if matches!(m["type"].as_str(), Some("attributeReport" | "readResponse")) {
                dev.endpoint_mut(msg.endpoint)
                    .cache_attributes(&msg.cluster, &msg.data);
            }
            let dev = Arc::new(dev);
            let meta = Meta::new(&def, &dev, reg.store(), &options, &state);
            let got = Json::Object(received(&reg, &def, &msg, &meta));
            if js_numbers(&got) != js_numbers(&m["expected"]) {
                failures.push(format!("{model} {m}\n  got {got}"));
            }
        }
        for s in device["sets"].as_array().into_iter().flatten() {
            let got = run_set(&reg, &def, &dev, s);
            if !same(&def, &got, &s["expected"]) {
                failures.push(format!("{model} {s}\n  got {got}"));
            }
        }
        for g in device["gets"].as_array().into_iter().flatten() {
            let got = run_get(&reg, &def, &dev, g);
            if !same(&def, &got, &g["expected"]) {
                failures.push(format!("{model} get {g}\n  got {got}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn thermostats_match_herdsman() {
    replay(include_str!("fixtures/thermostats.json"));
}

#[test]
fn bosch_matches_herdsman() {
    replay(include_str!("fixtures/bosch.json"));
}

#[test]
fn hue_and_ikea_match_herdsman() {
    replay(include_str!("fixtures/hue_ikea.json"));
}

#[test]
fn aqara_matches_herdsman() {
    replay(include_str!("fixtures/aqara.json"));
}

#[test]
fn aqara_classics_match_herdsman() {
    replay(include_str!("fixtures/aqara_classic.json"));
}

#[test]
fn tuya_led_controllers_match_herdsman() {
    replay(include_str!("fixtures/tuya_led.json"));
}

#[test]
fn sunricher_matches_herdsman() {
    replay(include_str!("fixtures/sunricher.json"));
}

#[test]
fn d2g_vendors_match_herdsman() {
    replay(include_str!("fixtures/d2g.json"));
}

/// The converters whose scripts use the native `get_key`, `js_text`, `js_int`, `regex_match` and
/// `regex_test` in place of hand-written copies (Sinopé, Terncy, custom DIY, LeTV, Yale, Moes,
/// Vsmart, Heiman, Lytko, Aqara).
#[test]
fn script_helpers_match_herdsman() {
    replay(include_str!("fixtures/script_helpers.json"));
}

/// D4: the Zemismart screen switches' silent commands and datapoints, and their gang names.
#[test]
fn d4_tuya_switches_match_herdsman() {
    replay(include_str!("fixtures/d4.json"));
}

/// D5: the Lidl HG06467 Christmas lights: their modes, colors, effects and the state they keep.
#[test]
fn d5_tuya_lights_match_herdsman() {
    replay(include_str!("fixtures/d5.json"));
}
