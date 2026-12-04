//! `fz.level_config` / `tz.level_config`: the genLevelCtrl transition times, startup and on
//! level and `execute_if_off` as the `level_config` object (part of every `m.light`).

use std::sync::Arc;

use anyhow::{Result, bail};
use serde_json::{Value as Json, json};

use crate::devices::converters::{fz, read, write};
use crate::devices::{
    Action, FromZigbee, GetImpl, Payload, REPORT, SetImpl, SetResult, ToZigbee, number_json,
};
use crate::js;

/// `fz.level_config`
pub fn fz_level_config() -> FromZigbee {
    fz(
        "genLevelCtrl",
        REPORT,
        vec![],
        Arc::new(|msg, meta| {
            let d = &msg.data;
            let number = |k: &str| d.get(k).map(js::number);
            let mut c = Payload::new();
            if let Some(v) = number("onOffTransitionTime") {
                c.insert("on_off_transition_time".into(), number_json(v / 10.0));
            }
            for (attribute, key) in [
                ("onTransitionTime", "on_transition_time"),
                ("offTransitionTime", "off_transition_time"),
            ] {
                if let Some(v) = number(attribute) {
                    c.insert(key.into(), preset(v, 65535.0, "disabled", v / 10.0));
                }
            }
            if let Some(v) = number("startUpCurrentLevel") {
                let value = if v == 0.0 {
                    json!("minimum")
                } else {
                    preset(v, 255.0, "previous", v)
                };
                c.insert("current_level_startup".into(), value);
            }
            if let Some(v) = number("onLevel") {
                c.insert("on_level".into(), preset(v, 255.0, "previous", v));
            }
            if let Some(v) = number("options") {
                c.insert("execute_if_off".into(), json!(js::to_uint32(v) & 1 != 0));
            }
            (!c.is_empty())
                .then(|| Payload::from_iter([(meta.postfix("level_config", msg), Json::Object(c))]))
        }),
    )
}

/// `name` for `special`, else the number `otherwise`.
fn preset(v: f64, special: f64, name: &str, otherwise: f64) -> Json {
    if v == special {
        json!(name)
    } else {
        number_json(otherwise)
    }
}

/// A transition time in seconds (tenths on the wire; "disabled" = 0xffff, the
/// `on_off_transition_time`). A number is multiplied by 10, a numeric string is not (herdsman).
fn transition_time(v: &Json) -> f64 {
    let t = match v {
        Json::Number(n) => n.as_f64().unwrap_or(f64::NAN) * 10.0,
        Json::String(s) if s.eq_ignore_ascii_case("disabled") => 65535.0,
        other => js::number(other),
    };
    if t > 65535.0 {
        65534.0
    } else if t < 0.0 {
        0.0
    } else {
        t
    }
}

/// A level with its presets (`previous` = 255, `minimum` = 0 when allowed), clamped to
/// `[low, 254]` like herdsman (above 255 becomes 254, below `low` becomes `below`).
fn level(v: &Json, minimum: bool, low: f64, below: f64) -> f64 {
    let l = match v {
        Json::String(s) if s.eq_ignore_ascii_case("previous") => 255.0,
        Json::String(s) if minimum && s.eq_ignore_ascii_case("minimum") => 0.0,
        other => js::number(other),
    };
    if l > 255.0 {
        254.0
    } else if l < low {
        below
    } else {
        l
    }
}

/// `on_level` as `tz.level_config` (and IKEA's `bulbOnEvent`) writes it: `previous` is 255,
/// otherwise clamped to `[1, 254]`.
pub(crate) fn on_level(v: &Json) -> f64 {
    level(v, false, 1.0, 1.0)
}

fn level_config_set(key: &str, value: &Json) -> Result<SetResult> {
    let parsed;
    let value = match value {
        Json::String(s) => {
            parsed = serde_json::from_str::<Json>(s)
                .map_err(|_| anyhow::anyhow!("Payload is not valid JSON"))?;
            &parsed
        }
        v => v,
    };
    let Some(v) = value.as_object() else {
        bail!("'{key}' is not an object, got {value}");
    };
    let given = |k: &str| v.get(k).filter(|x| !x.is_null());
    let (mut actions, mut state): (Vec<Action>, Payload) = (vec![], Payload::new());
    let mut put = |attribute: &str, wire: f64, key: &str, published: Json| {
        actions.push(write("genLevelCtrl", attribute, number_json(wire)));
        state.insert(key.into(), published);
    };
    if let Some(t) = given("on_off_transition_time") {
        let t = (js::number(t) * 10.0).clamp(0.0, 65535.0);
        put(
            "onOffTransitionTime",
            t,
            "on_off_transition_time",
            number_json(t / 10.0),
        );
    }
    for (k, attribute) in [
        ("on_transition_time", "onTransitionTime"),
        ("off_transition_time", "offTransitionTime"),
    ] {
        if let Some(t) = given(k) {
            let t = transition_time(t);
            put(attribute, t, k, preset(t, 65535.0, "disabled", t / 10.0));
        }
    }
    if let Some(l) = given("current_level_startup") {
        let l = level(l, true, 0.0, 1.0);
        let published = if l == 0.0 {
            json!("minimum")
        } else {
            preset(l, 255.0, "previous", l)
        };
        put("startUpCurrentLevel", l, "current_level_startup", published);
    }
    if let Some(l) = given("on_level") {
        let l = on_level(l);
        put("onLevel", l, "on_level", preset(l, 255.0, "previous", l));
    }
    if let Some(x) = given("execute_if_off") {
        let on = js::truthy(x);
        put(
            "options",
            f64::from(u8::from(on)),
            "execute_if_off",
            json!(on),
        );
    }
    Ok(SetResult {
        actions,
        state: if state.is_empty() {
            Payload::new()
        } else {
            Payload::from_iter([("level_config".into(), Json::Object(state))])
        },
    })
}

/// `tz.level_config` (each attribute written on its own; reads tolerate missing attributes)
pub fn tz_level_config() -> ToZigbee {
    ToZigbee {
        keys: vec!["level_config".into()],
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            level_config_set(key, value)
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok([
                "onOffTransitionTime",
                "onTransitionTime",
                "offTransitionTime",
                "startUpCurrentLevel",
                "onLevel",
                "options",
            ]
            .iter()
            .map(|a| Action::Optional(Box::new(read("genLevelCtrl", &[a]))))
            .collect())
        }))),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_translates_presets_and_clamps() {
        let r = level_config_set(
            "level_config",
            &json!({"on_transition_time": "disabled", "off_transition_time": 1.5,
                    "current_level_startup": "previous", "on_level": 300, "execute_if_off": 1}),
        )
        .unwrap();
        assert_eq!(
            Json::Object(r.state),
            json!({"level_config": {"on_transition_time": "disabled", "off_transition_time": 1.5,
                   "current_level_startup": "previous", "on_level": 254, "execute_if_off": true}})
        );
        assert_eq!(r.actions.len(), 5);
        assert_eq!(
            r.actions[1],
            write("genLevelCtrl", "offTransitionTime", json!(15))
        );
        // a JSON string payload, numeric strings aren't multiplied
        let r = level_config_set(
            "level_config",
            &json!("{\"on_transition_time\": \"5\", \"current_level_startup\": -3}"),
        )
        .unwrap();
        assert_eq!(
            r.state["level_config"],
            json!({"on_transition_time": 0.5, "current_level_startup": 1})
        );
        assert!(level_config_set("level_config", &json!(5)).is_err());
    }
}
