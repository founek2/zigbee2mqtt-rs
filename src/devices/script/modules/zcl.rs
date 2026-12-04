//! `zcl::*`: device actions (read / write / command / bind / report / save_attributes / ...).

use rhai::{Array, Dynamic, FuncRegistration, Map, Module};
use serde_json::Value as Json;

use crate::devices::ClusterSide;
use crate::devices::script::RhaiResult;
use crate::devices::script::convert::{attr_name, cast_all, err, opt_endpoint, opt_u16, to_json};
use crate::devices::{Action, ZclAction};
use crate::protocol::zcl;

fn command_id(cluster: &str, command: &Dynamic) -> RhaiResult<(u8, bool)> {
    if let Ok(id) = command.as_int() {
        return Ok((
            u8::try_from(id).map_err(|_| "command id out of range")?,
            true,
        ));
    }
    let name = command.to_string();
    Ok(match (cluster, name.as_str()) {
        ("genOnOff", "off") => (0, true),
        ("genOnOff", "on") => (1, true),
        ("genOnOff", "toggle") => (2, true),
        ("genIdentify", "identify") => (0, true),
        ("ssIasZone", "enrollRsp") => (0, true),
        _ => {
            return err(format!(
                "unknown command '{name}' of cluster '{cluster}', use the numeric id"
            ));
        }
    })
}

/// `#{ profile: 0xc001 }` (herdsman `{profileId}`) sends the action with that profile.
fn with_profile(action: ZclAction, opts: &Map) -> Action {
    match opt_u16(opts, "profile") {
        Some(profile) => Action::WithProfile {
            profile,
            action: Box::new(action),
        },
        None => Action::Zcl(action),
    }
}

pub(in crate::devices::script) fn zcl_module() -> Module {
    let mut m = Module::new();
    fn read(cluster: &str, attrs: Array, opts: &Map) -> Action {
        with_profile(
            ZclAction::read(cluster, attrs.iter().map(attr_name))
                .endpoint(opt_endpoint(opts))
                .manufacturer(opt_u16(opts, "manufacturer_code")),
            opts,
        )
    }
    fn write(
        cluster: &str,
        attr: Dynamic,
        data_type: &str,
        value: Dynamic,
        opts: &Map,
    ) -> RhaiResult<Action> {
        let dt = zcl::data_type_from_name(data_type)
            .ok_or_else(|| format!("unknown data type '{data_type}'"))?;
        Ok(with_profile(
            ZclAction::write(cluster, vec![(attr_name(&attr), Some(dt), to_json(&value))])
                .endpoint(opt_endpoint(opts))
                .manufacturer(opt_u16(opts, "manufacturer_code"))
                .disable_response(
                    opts.get("disable_response")
                        .and_then(|v| v.as_bool().ok())
                        .unwrap_or(false),
                ),
            opts,
        ))
    }
    fn command(cluster: &str, cmd: Dynamic, payload: Array, opts: &Map) -> RhaiResult<Action> {
        let (command, cluster_specific) = command_id(cluster, &cmd)?;
        let payload = payload
            .iter()
            .map(|b| {
                b.as_int()
                    .ok()
                    .and_then(|b| u8::try_from(b).ok())
                    .ok_or("payload must be an array of bytes")
            })
            .collect::<Result<Vec<u8>, _>>()?;
        Ok(with_profile(
            ZclAction::Command {
                endpoint: opt_endpoint(opts),
                cluster: cluster.into(),
                command,
                cluster_specific,
                payload,
                manufacturer_code: opt_u16(opts, "manufacturer_code"),
                disable_response: opts
                    .get("disable_response")
                    .and_then(|v| v.as_bool().ok())
                    .unwrap_or(false),
            },
            opts,
        ))
    }
    fn save_attributes(cluster: &str, data: &Dynamic, opts: &Map) -> RhaiResult<Action> {
        let Json::Object(data) = to_json(data) else {
            return err("save_attributes: data must be a map");
        };
        Ok(Action::Zcl(ZclAction::SaveAttributes {
            endpoint: opt_endpoint(opts),
            cluster: cluster.into(),
            data,
        }))
    }
    FuncRegistration::new("read")
        .set_into_module(&mut m, |c: &str, a: Array| read(c, a, &Map::new()));
    FuncRegistration::new("read")
        .set_into_module(&mut m, |c: &str, a: Array, o: Map| read(c, a, &o));
    FuncRegistration::new("write")
        .set_into_module(&mut m, |c: &str, a: Dynamic, t: &str, v: Dynamic| {
            write(c, a, t, v, &Map::new())
        });
    FuncRegistration::new("write").set_into_module(
        &mut m,
        |c: &str, a: Dynamic, t: &str, v: Dynamic, o: Map| write(c, a, t, v, &o),
    );
    FuncRegistration::new("command").set_into_module(&mut m, |c: &str, cmd: Dynamic| {
        command(c, cmd, Array::new(), &Map::new())
    });
    FuncRegistration::new("command").set_into_module(&mut m, |c: &str, cmd: Dynamic, p: Array| {
        command(c, cmd, p, &Map::new())
    });
    FuncRegistration::new("command")
        .set_into_module(&mut m, |c: &str, cmd: Dynamic, p: Array, o: Map| {
            command(c, cmd, p, &o)
        });
    // `for (const id of ids) { const ep = device.getEndpoint(id); if (ep) { ...actions } }`
    FuncRegistration::new("for_endpoints").set_into_module(
        &mut m,
        |ids: Array, actions: Array| -> RhaiResult<Action> {
            let ids = ids
                .iter()
                .map(|i| {
                    i.as_int()
                        .ok()
                        .and_then(|i| u8::try_from(i).ok())
                        .ok_or("for_endpoints: endpoint IDs must be numbers")
                })
                .collect::<Result<_, _>>()?;
            let actions = cast_all(actions, "Action").map_err(|e| e.to_string())?;
            Ok(Action::ForEachEndpoint {
                endpoints: crate::devices::EndpointSelector::Ids(ids),
                actions,
            })
        },
    );
    // a read that fails with `error` unless the device answers `attribute` = `value`
    FuncRegistration::new("expect_read").set_into_module(
        &mut m,
        |read: Action, attribute: &str, value: Dynamic, error: &str| -> RhaiResult<Action> {
            let Action::Zcl(action @ ZclAction::Read { .. }) = read else {
                return err("expect_read: the first argument must be zcl::read(..)");
            };
            Ok(Action::ExpectRead {
                action: Box::new(action),
                attribute: attribute.into(),
                value: to_json(&value),
                error: error.into(),
            })
        },
    );
    // `try { await ... } catch { }`: a failure is only logged
    // herdsman `setTimeout(() => publish(..))` / timers kept in `globalStore`
    FuncRegistration::new("timer").set_into_module(
        &mut m,
        |key: &str, ms: i64, a: Action| -> RhaiResult<Action> {
            Ok(Action::Timer {
                key: key.into(),
                ms: u64::try_from(ms).map_err(|_| "timer: ms must not be negative")?,
                action: Box::new(a),
            })
        },
    );
    // `if (<device predicate>) { ...actions } else { ...otherwise }`
    FuncRegistration::new("if_device").set_into_module(&mut m, |c: Map, actions: Array| {
        if_device(&c, actions, Array::new())
    });
    FuncRegistration::new("if_device")
        .set_into_module(&mut m, |c: Map, actions: Array, otherwise: Array| {
            if_device(&c, actions, otherwise)
        });
    // `try { ...actions } catch { }`: the first failure skips the rest
    FuncRegistration::new("attempt").set_into_module(
        &mut m,
        |actions: Array| -> RhaiResult<Action> {
            Ok(Action::Try {
                actions: cast_all(actions, "Action").map_err(|e| e.to_string())?,
                fallback: vec![],
            })
        },
    );
    FuncRegistration::new("cancel_timers")
        .set_into_module(&mut m, |key: &str| Action::CancelTimers { key: key.into() });
    FuncRegistration::new("publish_state").set_into_module(
        &mut m,
        |p: Map| -> RhaiResult<Action> {
            match to_json(&Dynamic::from_map(p)) {
                serde_json::Value::Object(map) => Ok(Action::PublishState(map)),
                _ => Err("publish_state: expected a map".into()),
            }
        },
    );
    FuncRegistration::new("optional")
        .set_into_module(&mut m, |a: Action| Action::Optional(Box::new(a)));
    // `await utils.sleep(ms)` before a request (not waited for)
    FuncRegistration::new("delayed").set_into_module(&mut m, |ms: i64, a: Action| {
        Action::Delayed {
            ms: u64::try_from(ms).unwrap_or(0),
            action: Box::new(a),
        }
    });
    for (name, side) in [
        ("attach_input_cluster", ClusterSide::Input),
        ("attach_output_cluster", ClusterSide::Output),
    ] {
        FuncRegistration::new(name).set_into_module(
            &mut m,
            move |c: &str, o: Map| -> RhaiResult<Action> {
                Ok(Action::AttachCluster {
                    endpoint: opt_endpoint(&o).ok_or(format!("{name}: missing endpoint"))?,
                    cluster: c.into(),
                    side,
                })
            },
        );
    }
    FuncRegistration::new("ensure_ias_enrollment").set_into_module(
        &mut m,
        |endpoint: i64| -> RhaiResult<Action> {
            u8::try_from(endpoint)
                .map(|endpoint| Action::EnsureIasEnrollment { endpoint })
                .map_err(|_| format!("invalid endpoint {endpoint}").into())
        },
    );
    FuncRegistration::new("set_power_source").set_into_module(&mut m, |p: &str| {
        Action::SetDeviceField {
            field: "powerSource".into(),
            value: Json::String(p.into()),
            only_if: None,
        }
    });
    FuncRegistration::new("save_attributes").set_into_module(&mut m, |c: &str, d: Dynamic| {
        save_attributes(c, &d, &Map::new())
    });
    FuncRegistration::new("save_attributes")
        .set_into_module(&mut m, |c: &str, d: Dynamic, o: Map| {
            save_attributes(c, &d, &o)
        });
    FuncRegistration::new("bind").set_into_module(&mut m, |c: &str| {
        Action::Zcl(ZclAction::Bind {
            endpoint: None,
            cluster: c.into(),
        })
    });
    FuncRegistration::new("bind").set_into_module(&mut m, |c: &str, o: Map| {
        Action::Zcl(ZclAction::Bind {
            endpoint: opt_endpoint(&o),
            cluster: c.into(),
        })
    });
    FuncRegistration::new("unbind_if_bound").set_into_module(&mut m, |c: &str, o: Map| {
        Action::Zcl(ZclAction::Unbind {
            endpoint: opt_endpoint(&o),
            cluster: c.into(),
        })
    });
    fn report(
        c: &str,
        a: &str,
        min: i64,
        max: i64,
        change: &Dynamic,
        o: &Map,
    ) -> RhaiResult<Action> {
        Ok(Action::Zcl(ZclAction::ConfigureReporting {
            endpoint: opt_endpoint(o),
            cluster: c.into(),
            attribute: a.into(),
            min: u16::try_from(min).map_err(|_| "min out of range")?,
            max: u16::try_from(max).map_err(|_| "max out of range")?,
            change: to_json(change),
        }))
    }
    FuncRegistration::new("report").set_into_module(
        &mut m,
        |c: &str, a: &str, min: i64, max: i64, change: Dynamic| {
            report(c, a, min, max, &change, &Map::new())
        },
    );
    FuncRegistration::new("report").set_into_module(
        &mut m,
        |c: &str, a: &str, min: i64, max: i64, change: Dynamic, o: Map| {
            report(c, a, min, max, &change, &o)
        },
    );
    m
}

/// `#{ manufacturer_name: [..], app_version: [..], sw_build_id: [..] }` of `zcl::if_device`.
pub(in crate::devices::script) fn device_condition(
    c: &Map,
) -> RhaiResult<crate::devices::DeviceCondition> {
    const KEYS: [&str; 5] = [
        "manufacturer_name",
        "app_version",
        "sw_build_id",
        "all",
        "any",
    ];
    if let Some(k) = c.keys().find(|k| !KEYS.contains(&k.as_str())) {
        return Err(format!("device condition: unknown key '{k}' (expected {KEYS:?})").into());
    }
    let list = |k: &str| -> Vec<Dynamic> {
        c.get(k)
            .and_then(|v| v.clone().into_array().ok())
            .unwrap_or_default()
    };
    let app_versions = list("app_version")
        .iter()
        .map(|v| {
            v.as_int()
                .ok()
                .and_then(|v| u64::try_from(v).ok())
                .ok_or("if_device: app_version must be numbers")
        })
        .collect::<Result<_, _>>()?;
    let any = list("any")
        .into_iter()
        .map(|v| {
            let m = v
                .try_cast::<Map>()
                .ok_or("device condition: 'any' must hold condition maps")?;
            device_condition(&m)
        })
        .collect::<RhaiResult<_>>()?;
    Ok(crate::devices::DeviceCondition {
        manufacturer_names: list("manufacturer_name")
            .iter()
            .map(ToString::to_string)
            .collect(),
        app_versions,
        sw_build_ids: list("sw_build_id")
            .iter()
            .map(ToString::to_string)
            .collect(),
        all: c.get("all").and_then(|v| v.as_bool().ok()).unwrap_or(false),
        any,
    })
}

fn if_device(c: &Map, actions: Array, otherwise: Array) -> RhaiResult<Action> {
    Ok(Action::IfDevice {
        condition: device_condition(c)?,
        actions: cast_all(actions, "Action").map_err(|e| e.to_string())?,
        otherwise: cast_all(otherwise, "Action").map_err(|e| e.to_string())?,
    })
}
