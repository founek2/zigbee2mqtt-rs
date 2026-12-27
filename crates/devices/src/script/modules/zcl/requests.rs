//! The requests of `zcl::`: read, write, command, command_response, report, send_report, bind, ...

use rhai::{Array, Dynamic, FuncRegistration, Map, Module};
use serde_json::Value as Json;

use super::options::{DEFAULT_RESPONSE, FRAME, Options, REQUEST, RESPONSE, WRITE_UNDIV};
use crate::action::TimeEpoch;
use crate::extends::{
    MEASUREMENT_REPORTING, configure_for_binding, configure_for_reading, configure_for_reporting,
};
use crate::script::RhaiResult;
use crate::script::convert::{attr_name, endpoint_names, err, strict_bytes, to_json};
use crate::script::extend_fns::{access_value, reporting_config};
use crate::{
    Action, Answer, ClusterSide, CommandKey, CommandPayload, ReportingItem, ZclAction, ZclCommand,
};
use protocol::zcl;

/// `zcl::command(cluster, command, payload)`: herdsman's `endpoint.command(..)`. The command is
/// a name or a numeric ID, of herdsman's cluster table or of a custom cluster of the device; the
/// payload is a map of the command's parameters (encoded like herdsman does when it is sent) or
/// the encoded bytes (clusters the table doesn't know, raw frames).
fn command_payload(
    command: &Dynamic,
    payload: &Dynamic,
) -> RhaiResult<(CommandKey, CommandPayload)> {
    let key = match command.as_int() {
        Ok(id) => CommandKey::Id(u8::try_from(id).map_err(|_| "command id out of range")?),
        Err(_) => CommandKey::Name(command.to_string()),
    };
    if payload.is_map() {
        let Json::Object(params) = to_json(payload) else {
            return err("payload must be a map of parameters or an array of bytes");
        };
        return Ok((key, CommandPayload::Params(params)));
    }
    let Some(array) = payload.read_lock::<Array>() else {
        return err("payload must be a map of parameters or an array of bytes");
    };
    Ok((key, CommandPayload::Bytes(strict_bytes(&array, "payload")?)))
}

fn data_type(name: &str) -> RhaiResult<u8> {
    zcl::data_type_from_name(name).ok_or_else(|| format!("unknown data type '{name}'").into())
}

/// The data type of an attribute record: a name, a number (also one herdsman doesn't define,
/// whose value is written as it is: Livolo's 1, 2, 4, 136) or `()`, herdsman's `undefined`.
pub(super) fn record_type(t: &Dynamic) -> RhaiResult<Option<u8>> {
    if t.is_unit() {
        return Ok(None);
    }
    match t.as_int() {
        Ok(id) => Ok(Some(
            u8::try_from(id).map_err(|_| format!("data type {id} out of range"))?,
        )),
        Err(_) => data_type(&t.to_string()).map(Some),
    }
}

fn read(cluster: &str, attrs: &Array, opts: &Map) -> RhaiResult<Action> {
    let o = Options::new("read", opts, &[REQUEST, RESPONSE])?;
    o.wrap(
        ZclAction::read(cluster, attrs.iter().map(attr_name))
            .endpoint(o.endpoint()?)
            .manufacturer(o.manufacturer_code()?)
            .disable_response(o.flag("disable_response")?),
    )
}

/// `ep.write(cluster, {a: 1, ..}, options)`: the attributes as `(name, type, value)`, without a
/// type the cluster's.
fn write_attributes(
    function: &'static str,
    cluster: &str,
    attributes: Vec<(String, Option<u8>, Json)>,
    opts: &Map,
    extra: &[&str],
) -> RhaiResult<Action> {
    let o = Options::new(
        function,
        opts,
        &[REQUEST, RESPONSE, FRAME, WRITE_UNDIV, extra],
    )?;
    o.wrap(
        ZclAction::write(cluster, attributes)
            .endpoint(o.endpoint()?)
            .manufacturer(o.manufacturer_code()?)
            .disable_response(o.flag("disable_response")?),
    )
}

fn write(
    cluster: &str,
    attr: &Dynamic,
    t: &str,
    value: &Dynamic,
    opts: &Map,
) -> RhaiResult<Action> {
    let attribute = (attr_name(attr), Some(data_type(t)?), to_json(value));
    write_attributes("write", cluster, vec![attribute], opts, &[])
}

/// `ep.write(cluster, {a: 1, b: 2})`: `[[name, value], ..]` in herdsman's order, each also
/// `[name, type, value]`; without a type the cluster's
fn write_all(cluster: &str, attributes: Array, opts: &Map) -> RhaiResult<Action> {
    let attributes = attribute_list("write", attributes)?;
    write_attributes("write", cluster, attributes, opts, &[])
}

/// `[[name, value], ..]` of `function`, each also `[name, type, value]`.
fn attribute_list(
    function: &str,
    attributes: Array,
) -> RhaiResult<Vec<(String, Option<u8>, Json)>> {
    let shape = || format!("{function}: each attribute is [name, value] or [name, type, value]");
    attributes
        .into_iter()
        .map(|entry| {
            let entry = entry.into_array().map_err(|_| shape())?;
            match entry.as_slice() {
                [name, value] => Ok((attr_name(name), None, to_json(value))),
                [name, t, value] => Ok((attr_name(name), record_type(t)?, to_json(value))),
                _ => Err(shape().into()),
            }
        })
        .collect()
}

/// herdsman `endpoint.report(cluster, {a: 1, ..}, options)`: `zcl::send_report(cluster, [[name,
/// value], ..], options)` (each entry also `[name, type, value]`, as `zcl::write`'s);
/// `direction: "server_to_client"` is herdsman's `{direction: Zcl.Direction.SERVER_TO_CLIENT}`
fn send_report(cluster: &str, attributes: Array, opts: &Map) -> RhaiResult<Action> {
    let o = Options::new("send_report", opts, &[REQUEST, RESPONSE, &["direction"]])?;
    let server_to_client = o.server_to_client()?.unwrap_or(false);
    o.wrap(
        ZclAction::Report {
            endpoint: o.endpoint()?,
            cluster: cluster.into(),
            attributes: attribute_list("send_report", attributes)?,
            manufacturer_code: o.manufacturer_code()?,
            server_to_client,
            disable_response: false,
        }
        .disable_response(o.flag("disable_response")?),
    )
}

/// zcl::write(cluster, attribute, type, <the local time since 2000 when it runs>, options);
/// `epoch: 1970` in the options counts from 1970 (`Date.now() / 1000`)
fn write_local_time(cluster: &str, attr: &Dynamic, t: &str, opts: &Map) -> RhaiResult<Action> {
    let epoch = match opts.get("epoch").map(Dynamic::as_int) {
        None | Some(Ok(2000)) => TimeEpoch::Y2000,
        Some(Ok(1970)) => TimeEpoch::Unix,
        Some(_) => return err("write_local_time: epoch must be 1970 or 2000"),
    };
    let attribute = (attr_name(attr), Some(data_type(t)?), Json::from(0));
    let write = write_attributes(
        "write_local_time",
        cluster,
        vec![attribute],
        opts,
        &["epoch"],
    )?;
    Ok(Action::WriteLocalTime(Box::new(write), epoch))
}

fn command(cluster: &str, cmd: &Dynamic, payload: &Dynamic, opts: &Map) -> RhaiResult<Action> {
    let o = Options::new("command", opts, &[REQUEST, RESPONSE, FRAME])?;
    let (command, payload) = command_payload(cmd, payload)?;
    o.wrap(ZclAction::Command(ZclCommand {
        endpoint: o.endpoint()?,
        manufacturer_code: o.manufacturer_code()?,
        disable_response: o.flag("disable_response")?,
        disable_default_response: o.flag("disable_default_response")?,
        ..ZclCommand::with(cluster, command, payload)
    }))
}

/// herdsman `endpoint.zclCommandBroadcast(endpoint, address, cluster, command, payload, opts)`:
/// `command` to the devices behind a broadcast address (0xffff: all, sleeping ones included)
/// with the cluster on `endpoint` (255: on any). `endpoint` in the options is the one it is sent
/// from.
fn command_broadcast(
    endpoint: i64,
    address: i64,
    cluster: &str,
    cmd: &Dynamic,
    payload: &Dynamic,
    opts: &Map,
) -> RhaiResult<Action> {
    let o = Options::new("command_broadcast", opts, &[REQUEST])?;
    let (command, payload) = command_payload(cmd, payload)?;
    o.wrap(ZclAction::Broadcast {
        command: ZclCommand {
            endpoint: o.endpoint()?,
            manufacturer_code: o.manufacturer_code()?,
            ..ZclCommand::with(cluster, command, payload)
        },
        address: u16::try_from(address).map_err(|_| "command_broadcast: bad address")?,
        endpoint: u8::try_from(endpoint).map_err(|_| "command_broadcast: bad endpoint")?,
    })
}

/// herdsman `endpoint.commandResponse(cluster, command, payload, opts, tsn)`: a command of the
/// cluster's `commandsResponse` (`tsn` in the options: the answered command's `msg.tsn`), sent
/// server to client with the cluster's manufacturer code, not waited for
fn command_response(
    cluster: &str,
    cmd: &Dynamic,
    payload: &Dynamic,
    opts: &Map,
) -> RhaiResult<Action> {
    let o = Options::new("command_response", opts, &[REQUEST, &["tsn"]])?;
    let (command, payload) = command_payload(cmd, payload)?;
    o.wrap(ZclAction::Response {
        endpoint: o.endpoint()?,
        cluster: cluster.into(),
        answer: Answer::Command {
            command,
            payload,
            tsn: o.int("tsn")?,
        },
    })
}

/// herdsman `endpoint.readResponse(cluster, tsn, {a: 1, ..}, options)`: `zcl::read_response(
/// cluster, tsn, [[name, value], ..], options)`, each entry also `[name, type, value]`
/// (`[8194, 0x0e, 0]`), sent server to client and not waited for
fn read_response(cluster: &str, tsn: i64, attributes: Array, opts: &Map) -> RhaiResult<Action> {
    // `disableResponse` / `writeUndiv`, which herdsman passes on and doesn't read here
    let o = Options::new(
        "read_response",
        opts,
        &[REQUEST, FRAME, RESPONSE, WRITE_UNDIV],
    )?;
    o.wrap(ZclAction::Response {
        endpoint: o.endpoint()?,
        cluster: cluster.into(),
        answer: Answer::ReadResponse {
            tsn: u8::try_from(tsn).map_err(|_| "read_response: tsn is 0 to 255")?,
            attributes: attribute_list("read_response", attributes)?,
            manufacturer_code: o.manufacturer_code()?,
        },
    })
}

fn save_attributes(cluster: &str, data: &Dynamic, opts: &Map) -> RhaiResult<Action> {
    let o = Options::new("save_attributes", opts, &[&["endpoint"]])?;
    let Json::Object(data) = to_json(data) else {
        return err("save_attributes: data must be a map");
    };
    Ok(Action::Zcl(ZclAction::SaveAttributes {
        endpoint: o.endpoint()?,
        cluster: cluster.into(),
        data,
    }))
}

/// `zcl::report(cluster, attribute, min, max, change[, options])`; the attribute is a name, an
/// ID, or herdsman's `{ID, type}` as `#{ id, type: "uint16" }` (sent with that data type).
fn report(
    cluster: &str,
    attribute: &Dynamic,
    [min, max]: [i64; 2],
    change: &Dynamic,
    opts: &Map,
) -> RhaiResult<Action> {
    let item = reporting_item(attribute, [min, max], change)?;
    configure_reporting(cluster, vec![item], opts)
}

/// `zcl::report(cluster, [#{ attribute, min, max, change }, ..][, options])`: several attributes
/// in one frame (herdsman `endpoint.configureReporting(cluster, items, options)`).
fn report_items(cluster: &str, items: &Array, opts: &Map) -> RhaiResult<Action> {
    let items = items
        .iter()
        .map(|item| {
            let m = item
                .read_lock::<Map>()
                .ok_or("report: each item is a map #{ attribute, min, max, change }")?;
            let get = |k: &str| {
                m.get(k)
                    .ok_or_else(|| format!("report: an item needs '{k}'"))
            };
            let int = |k: &str| {
                get(k)?
                    .as_int()
                    .map_err(|_| format!("report: '{k}' must be an integer"))
            };
            reporting_item(
                get("attribute")?,
                [int("min")?, int("max")?],
                get("change")?,
            )
        })
        .collect::<RhaiResult<Vec<_>>>()?;
    if items.is_empty() {
        return err("report: no items");
    }
    configure_reporting(cluster, items, opts)
}

fn reporting_item(
    attribute: &Dynamic,
    [min, max]: [i64; 2],
    change: &Dynamic,
) -> RhaiResult<ReportingItem> {
    let (attribute, data_type) = match attribute.read_lock::<Map>() {
        Some(m) => {
            let id = m.get("id").ok_or("report: the attribute map needs an id")?;
            let name = m.get("type").map(ToString::to_string).unwrap_or_default();
            let dt = zcl::data_type_from_name(&name)
                .ok_or_else(|| format!("report: unknown data type '{name}'"))?;
            (attr_name(id), Some(dt))
        }
        None => (attr_name(attribute), None),
    };
    Ok(ReportingItem {
        attribute,
        min: u16::try_from(min).map_err(|_| "min out of range")?,
        max: u16::try_from(max).map_err(|_| "max out of range")?,
        change: to_json(change),
        data_type,
    })
}

fn configure_reporting(cluster: &str, items: Vec<ReportingItem>, opts: &Map) -> RhaiResult<Action> {
    let o = Options::new("report", opts, &[REQUEST, DEFAULT_RESPONSE])?;
    o.wrap(ZclAction::ConfigureReporting {
        endpoint: o.endpoint()?,
        cluster: cluster.into(),
        items,
        manufacturer_code: o.manufacturer_code()?,
    })
}

/// `zcl::bind(cluster, #{ endpoint, target, target_endpoint })`, or `#{ target_group: id }` for
/// herdsman's `endpoint.bind(cluster, groupID)` (a number is a group, created when missing).
fn bind(cluster: &str, opts: &Map) -> RhaiResult<Action> {
    let keys = ["endpoint", "target", "target_endpoint", "target_group"];
    let o = Options::new("bind", opts, &[&keys])?;
    Ok(Action::Zcl(ZclAction::Bind {
        endpoint: o.endpoint()?,
        cluster: cluster.into(),
        to: o.bind_target()?,
    }))
}

/// `zcl::record_binding(cluster, #{ endpoint, target, target_endpoint })`: herdsman's
/// `endpoint.addBinding(cluster, target)`.
fn record_binding(cluster: &str, opts: &Map) -> RhaiResult<Action> {
    let keys = ["endpoint", "target", "target_endpoint"];
    let o = Options::new("record_binding", opts, &[&keys])?;
    Ok(Action::RecordBinding {
        endpoint: o.endpoint()?.ok_or("record_binding: missing endpoint")?,
        cluster: cluster.into(),
        target: o.bind_target()?.ok_or("record_binding: missing target")?,
    })
}

/// `zcl::unbind_if_bound(cluster, #{ endpoint, target, target_endpoint, target_group })`:
/// herdsman's `endpoint.unbind(cluster, target)`, the coordinator without a target.
fn unbind_if_bound(cluster: &str, opts: &Map) -> RhaiResult<Action> {
    let keys = ["endpoint", "target", "target_endpoint", "target_group"];
    let o = Options::new("unbind_if_bound", opts, &[&keys])?;
    Ok(Action::Zcl(ZclAction::Unbind {
        endpoint: o.endpoint()?,
        cluster: cluster.into(),
        to: o.bind_target()?,
    }))
}

/// m.setupConfigureForReporting(cluster, attribute, {config, access, endpointNames}): bind +
/// report (+ read with GET) on the named endpoints, else on every endpoint with the cluster;
/// without a config or GET herdsman has no configure step: a step doing nothing
fn setup_reporting(args: &Map) -> RhaiResult<Action> {
    let text = |k: &str| {
        args.get(k)
            .map(ToString::to_string)
            .ok_or(format!("setup_reporting: missing '{k}'"))
    };
    let (cluster, attribute) = (text("cluster")?, text("attribute")?);
    let config = match args.get("config") {
        Some(c) if c.is_map() => Some(reporting_config(Some(c), MEASUREMENT_REPORTING)?),
        _ => None,
    };
    let access = access_value(args.get("access"), 0)?;
    Ok(configure_for_reporting(
        &cluster,
        &attribute,
        config,
        access,
        endpoint_names(args).as_deref(),
    )
    .unwrap_or(Action::ForEachEndpoint {
        endpoints: crate::EndpointSelector::Ids(vec![]),
        actions: vec![],
    }))
}

/// m.setupConfigureForReading(cluster, attributes, endpointNames, {manufacturerCode}): a read
/// on the named endpoints, else on every endpoint with the input cluster
fn setup_reading(cluster: &str, attributes: &Array, opts: &Map) -> RhaiResult<Action> {
    let o = Options::new(
        "setup_reading",
        opts,
        &[&["endpoint_names", "manufacturer_code"]],
    )?;
    let names: Vec<String> = attributes.iter().map(attr_name).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    Ok(configure_for_reading(
        cluster,
        &names,
        endpoint_names(opts).as_deref(),
        o.manufacturer_code()?,
    ))
}

/// m.setupConfigureForBinding(cluster, clusterType, endpointNames): a bind on the named
/// endpoints, else on every endpoint with the cluster on the side `cluster_type` names
/// (`"input"`, the default, or `"output"`)
fn setup_binding(cluster: &str, opts: &Map) -> RhaiResult<Action> {
    Options::new(
        "setup_binding",
        opts,
        &[&["endpoint_names", "cluster_type"]],
    )?;
    let side = match opts.get("cluster_type").map(ToString::to_string).as_deref() {
        None | Some("input") => ClusterSide::Input,
        Some("output") => ClusterSide::Output,
        Some(other) => {
            return Err(format!(
                "zcl::setup_binding: cluster_type must be \"input\" or \"output\", got '{other}'"
            )
            .into());
        }
    };
    Ok(configure_for_binding(
        cluster,
        side,
        endpoint_names(opts).as_deref(),
    ))
}

pub(super) fn register(m: &mut Module) {
    let none = Map::new;
    FuncRegistration::new("read").set_into_module(m, move |c: &str, a: Array| read(c, &a, &none()));
    FuncRegistration::new("read").set_into_module(m, |c: &str, a: Array, o: Map| read(c, &a, &o));
    FuncRegistration::new("write")
        .set_into_module(m, move |c: &str, a: Dynamic, t: &str, v: Dynamic| {
            write(c, &a, t, &v, &none())
        });
    FuncRegistration::new("write")
        .set_into_module(m, |c: &str, a: Dynamic, t: &str, v: Dynamic, o: Map| {
            write(c, &a, t, &v, &o)
        });
    FuncRegistration::new("write")
        .set_into_module(m, move |c: &str, a: Array| write_all(c, a, &none()));
    FuncRegistration::new("write")
        .set_into_module(m, |c: &str, a: Array, o: Map| write_all(c, a, &o));
    // `m.writeTimeDaily({endpointId})`'s poll: genTime `time` = the local time since 2000
    FuncRegistration::new("write_local_time").set_into_module(
        m,
        |endpoint: i64| -> RhaiResult<Action> {
            let endpoint = u8::try_from(endpoint).map_err(|_| "write_local_time: bad endpoint")?;
            Ok(Action::write_time_daily(endpoint))
        },
    );
    FuncRegistration::new("write_local_time")
        .set_into_module(m, |c: &str, a: Dynamic, t: &str, o: Map| {
            write_local_time(c, &a, t, &o)
        });
    FuncRegistration::new("command").set_into_module(m, move |c: &str, cmd: Dynamic| {
        command(c, &cmd, &Dynamic::from_map(none()), &none())
    });
    FuncRegistration::new("command")
        .set_into_module(m, move |c: &str, cmd: Dynamic, p: Dynamic| {
            command(c, &cmd, &p, &none())
        });
    FuncRegistration::new("command")
        .set_into_module(m, |c: &str, cmd: Dynamic, p: Dynamic, o: Map| {
            command(c, &cmd, &p, &o)
        });
    FuncRegistration::new("command_broadcast").set_into_module(
        m,
        |ep: i64, address: i64, c: &str, cmd: Dynamic, p: Dynamic, o: Map| {
            command_broadcast(ep, address, c, &cmd, &p, &o)
        },
    );
    FuncRegistration::new("command_response")
        .set_into_module(m, move |c: &str, cmd: Dynamic, p: Dynamic| {
            command_response(c, &cmd, &p, &none())
        });
    FuncRegistration::new("command_response")
        .set_into_module(m, |c: &str, cmd: Dynamic, p: Dynamic, o: Map| {
            command_response(c, &cmd, &p, &o)
        });
    FuncRegistration::new("read_response")
        .set_into_module(m, move |c: &str, tsn: i64, a: Array| {
            read_response(c, tsn, a, &none())
        });
    FuncRegistration::new("read_response")
        .set_into_module(m, |c: &str, tsn: i64, a: Array, o: Map| {
            read_response(c, tsn, a, &o)
        });
    FuncRegistration::new("save_attributes").set_into_module(m, move |c: &str, d: Dynamic| {
        save_attributes(c, &d, &none())
    });
    FuncRegistration::new("save_attributes")
        .set_into_module(m, |c: &str, d: Dynamic, o: Map| save_attributes(c, &d, &o));
    FuncRegistration::new("report").set_into_module(
        m,
        move |c: &str, a: Dynamic, min: i64, max: i64, change: Dynamic| {
            report(c, &a, [min, max], &change, &none())
        },
    );
    FuncRegistration::new("report").set_into_module(
        m,
        |c: &str, a: Dynamic, min: i64, max: i64, change: Dynamic, o: Map| {
            report(c, &a, [min, max], &change, &o)
        },
    );
    FuncRegistration::new("report").set_into_module(m, move |c: &str, items: Array| {
        report_items(c, &items, &none())
    });
    FuncRegistration::new("report").set_into_module(m, |c: &str, items: Array, o: Map| {
        report_items(c, &items, &o)
    });
    FuncRegistration::new("send_report")
        .set_into_module(m, move |c: &str, a: Array| send_report(c, a, &none()));
    FuncRegistration::new("send_report")
        .set_into_module(m, |c: &str, a: Array, o: Map| send_report(c, a, &o));
    FuncRegistration::new("bind").set_into_module(m, move |c: &str| bind(c, &none()));
    FuncRegistration::new("bind").set_into_module(m, |c: &str, o: Map| bind(c, &o));
    FuncRegistration::new("record_binding")
        .set_into_module(m, |c: &str, o: Map| record_binding(c, &o));
    FuncRegistration::new("unbind_if_bound")
        .set_into_module(m, |c: &str, o: Map| unbind_if_bound(c, &o));
    FuncRegistration::new("setup_reporting").set_into_module(m, |args: Map| setup_reporting(&args));
    FuncRegistration::new("setup_binding")
        .set_into_module(m, move |c: &str| setup_binding(c, &none()));
    FuncRegistration::new("setup_binding")
        .set_into_module(m, |c: &str, o: Map| setup_binding(c, &o));
    FuncRegistration::new("setup_reading")
        .set_into_module(m, move |c: &str, a: Array| setup_reading(c, &a, &none()));
    FuncRegistration::new("setup_reading")
        .set_into_module(m, |c: &str, a: Array, o: Map| setup_reading(c, &a, &o));
}
