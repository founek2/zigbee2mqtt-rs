"""Rhai for a herdsman expose (JSON as published): an `e::<preset>()` when the expose is one of
the presets `crates/devices/src/script/modules/expose.rs` maps, `e::numeric/binary/enum_/text/composite`
with modifiers otherwise. What has no Rhai form raises ValueError (or KeyError for a missing
field); the caller words the blocker (`expose ..` / `option ..`)."""

import json

from ..rhai import rhai_map
from ..sources import expose_presets
from .tuya_exposes import tuya_expose


def q(s) -> str:
    """A string as exposes have it (JSON, non-ASCII kept)."""
    return json.dumps(s, ensure_ascii=False)


def num(v):
    return str(v) if not (isinstance(v, float) and v.is_integer()) else str(int(v))


ACCESS = {1: "access::STATE", 2: "access::SET", 3: "access::STATE_SET", 5: "access::STATE_GET", 7: "access::ALL"}


def acc_name(a):
    return ACCESS.get(a, str(a))


def from_preset(e):
    """e::<preset>() plus modifiers when the expose is a preset with other access / description /
    category / endpoint."""

    def strip(x):
        return {k: v for k, v in x.items() if k not in ("endpoint", "property")}

    for key, p in expose_presets().items():
        if p.get("name") != e.get("name") or p.get("type") != e.get("type"):
            continue
        diff = {k for k in set(strip(p)) | set(strip(e)) if strip(p).get(k) != strip(e).get(k)}
        if not diff <= {"access", "description", "category", "label"}:
            continue
        if "label" in diff and "label" not in e:
            continue
        call = "e::" + (key if "(" in key else key + "()")
        if "access" in diff:
            call += f".with_access({acc_name(e['access'])})"
        if "description" in diff:
            call += f".with_description({q(e['description'])})"
        if "label" in diff:
            call += f".with_label({q(e['label'])})"
        if "category" in diff:
            if "category" not in e:
                continue
            call += f".with_category({q(e['category'])})"
        if e.get("endpoint"):
            call += f".with_endpoint({q(e['endpoint'])})"
        return call
    return None


def light(e):
    """e::light() with the modifiers that give its features; anything else is unsupported."""
    out = "e::light()"
    feats = [f["name"] for f in e["features"]]
    if feats[:1] != ["state"]:
        raise ValueError(f"light features {feats}")
    by = {f["name"]: f for f in e["features"]}
    for f in feats[1:]:
        if f == "brightness":
            out += ".with_brightness()"
        elif f in ("min_brightness", "max_brightness"):
            out += f".with_{f}()"
        elif f in ("color_temp", "color_temp_startup"):
            out += f".with_{f}([{by[f]['value_min']}, {by[f]['value_max']}])"
        elif f in ("color_xy", "color_hs"):
            out += f".with_color([{q(f[-2:])}])"
        elif f == "level_config":
            names = [x["name"] for x in by[f]["features"]]
            all_six = [
                "on_off_transition_time",
                "on_transition_time",
                "off_transition_time",
                "execute_if_off",
                "on_level",
                "current_level_startup",
            ]
            out += (
                ".with_level_config()"
                if names == all_six
                else f".with_level_config([{', '.join(q(n) for n in names)}])"
            )
        else:
            raise ValueError(f"light feature {f}")
    for f in e["features"]:
        if f.get("access", 7) != 7:
            out += f".set_access({q(f['name'])}, {acc_name(f['access'])})"
    if e.get("endpoint"):
        out += f".with_endpoint({q(e['endpoint'])})"
    return out


def cover(e):
    """e::cover() with position / tilt and feature access."""
    feats = [f["name"] for f in e["features"]]
    if feats[:1] != ["state"] or set(feats[1:]) - {"position", "tilt"}:
        raise ValueError(f"cover features {feats}")
    out = "e::cover()" + "".join(f".with_{f}()" for f in feats[1:])
    defaults = {"state": 3, "position": 7, "tilt": 7}
    for f in e["features"]:
        if f.get("access") != defaults[f["name"]]:
            out += f".set_access({q(f['name'])}, {acc_name(f['access'])})"
        if f["name"] == "state" and f.get("values") != ["OPEN", "CLOSE", "STOP"]:
            raise ValueError(f"cover state values {f.get('values')}")
    if "description" in e:
        out += f".with_description({q(e['description'])})"
    if e.get("endpoint"):
        out += f".with_endpoint({q(e['endpoint'])})"
    return out


def fan(e):
    """e::fan() with herdsman's withState / withModes / withSpeed, in feature order."""
    out = "e::fan()"
    for f in e["features"]:
        n, acc = f["name"], f["access"]
        a = f", {acc_name(acc)}" if acc != 7 else ""
        if (
            n == "state"
            and f["type"] == "binary"
            and f.get("description") == "On/off state of this fan"
            and (f["value_on"], f["value_off"]) == ("ON", "OFF")
            and "value_toggle" not in f
        ):
            prop = f["property"]
            out += ".with_state()" if prop == "state" and not a else f".with_state({q(prop)}{a})"
        elif n == "mode" and f["type"] == "enum" and f["property"] == "fan_mode":
            out += f".with_modes([{', '.join(q(v) for v in f['values'])}]{a})"
        elif n == "speed" and f["type"] == "numeric" and f["property"] == "speed":
            lo, hi = f.get("value_min"), f.get("value_max")
            out += ".with_speed()" if (lo, hi) == (1, 254) and not a else f".with_speed({num(lo)}, {num(hi)}{a})"
        else:
            raise ValueError(f"fan feature {n}")
    if "description" in e:
        out += f".with_description({q(e['description'])})"
    if e.get("endpoint"):
        out += f".with_endpoint({q(e['endpoint'])})"
    return out


SETPOINTS = (
    "occupied_heating_setpoint",
    "current_heating_setpoint",
    "occupied_cooling_setpoint",
    "unoccupied_heating_setpoint",
    "unoccupied_cooling_setpoint",
)
CLIMATE_ENUMS = {
    "system_mode": "with_system_mode",
    "running_state": "with_running_state",
    "running_mode": "with_running_mode",
    "fan_mode": "with_fan_mode",
    "swing_mode": "with_swing_mode",
    "preset": "with_preset",
    "control_sequence_of_operation": "with_control_sequence_of_operation",
    "ac_louver_position": "with_ac_louver_position",
}


def climate(e):
    """e::climate() with herdsman's builders, in feature order."""
    out = "e::climate()"
    for f in e["features"]:
        n, a = f["name"], acc_name(f["access"])
        if n in SETPOINTS:
            if f.get("description") != "Temperature setpoint" or f.get("unit") != "°C":
                raise ValueError(f"climate setpoint {n}")
            out += f".with_setpoint({q(n)}, {num(f['value_min'])}, {num(f['value_max'])}, {num(f['value_step'])}, {a})"
        elif n == "local_temperature":
            out += f".with_local_temperature({a}, {q(f.get('description', ''))})"
        elif n == "local_temperature_calibration":
            out += (
                f".with_local_temperature_calibration({num(f['value_min'])}, {num(f['value_max'])}, "
                f"{num(f['value_step'])}, {a})"
            )
        elif n in CLIMATE_ENUMS:
            vals = "[" + ", ".join(q(v) for v in f["values"]) + "]"
            if n == "preset":
                if f["access"] != 3:
                    raise ValueError("climate preset access")
                out += f".with_preset({vals}, {q(f.get('description', ''))})"
            else:
                out += f".{CLIMATE_ENUMS[n]}({vals}, {a}, {q(f.get('description', ''))})"
        elif n in ("pi_heating_demand", "pi_cooling_demand"):
            out += f".with_{n}({a})"
        elif n == "setpoint_change_source" and f["access"] == 1:
            out += ".with_setpoint_change_source()"
        elif n == "schedule" and f["access"] == 7:
            # withWeeklySchedule(modes, ALL): the modes are the setpoints of a transition
            transition = f["features"][1]["item_type"]["features"]
            modes = [m for m in ("heat", "cool") if any(t["name"] == f"{m}Setpoint" for t in transition)]
            out += f".with_weekly_schedule([{', '.join(q(m) for m in modes)}])"
        else:
            raise ValueError(f"climate feature {n}")
    if "description" in e:
        out += f".with_description({q(e['description'])})"
    if e.get("endpoint"):
        out += f".with_endpoint({q(e['endpoint'])})"
    return out


def expose(e):
    tuya = tuya_expose(e)
    if tuya:
        return tuya
    t = e["type"]
    if t == "climate":
        return climate(e)
    if t == "light":
        return light(e)
    if t == "cover":
        return cover(e)
    if t == "fan":
        return fan(e)
    if t == "lock":
        # e.lock() (features as herdsman's preset; with an endpoint unsupported)
        preset = from_preset(e) if not e.get("endpoint") else None
        if not preset:
            raise ValueError(f"lock features {[f.get('property') for f in e['features']]}")
        return preset
    if t == "switch":
        feats = e["features"]
        state = feats[0]
        plain = [f["name"] for f in feats] == ["state"] and state.get("description") == "On/off state of the switch"
        if not plain:
            # the other Switch presets (`window_detection()`, `away_mode()`)
            preset = from_preset(e)
            if preset and not preset.startswith("e::switch_("):
                return preset

        def on_off_state(f):
            return f["name"] == "state" and f["type"] == "binary" and (f["value_on"], f["value_off"]) == ("ON", "OFF")

        # e.switch(description).withState(property, toggle, description, access)...
        # withEndpoint() postfixes the features' properties
        suffix = f"_{e['endpoint']}" if e.get("endpoint") else ""

        def feature_prop(f):
            return f["property"][: len(f["property"]) - len(suffix)] if f["property"].endswith(suffix) else None

        if (
            not all(on_off_state(f) and feature_prop(f) for f in feats)
            or feature_prop(state) != "state"
            or state.get("value_toggle") != "TOGGLE"
        ):
            raise ValueError(f"switch features {[f.get('description') for f in feats]}")
        desc = state.get("description")
        out = "e::switch_()" if desc == "On/off state of the switch" else f"e::switch_({q(desc)})"
        if state["access"] != 7:
            out += f'.set_access("state", {acc_name(state["access"])})'
        for f in feats[1:]:
            toggle = "true" if f.get("value_toggle") == "TOGGLE" else "false"
            extra = f", {acc_name(f['access'])}" if f["access"] != 7 else ""
            out += f".with_state({q(feature_prop(f))}, {toggle}, {q(f.get('description', ''))}{extra})"
        if "description" in e:
            out += f".with_description({q(e['description'])})"
        if e.get("label") and e["label"] != "Switch":
            out += f".with_label({q(e['label'])})"
        if e.get("endpoint"):
            out += f".with_endpoint({q(e['endpoint'])})"
        return out
    name, acc = e["name"], e["access"]
    preset = from_preset(e)
    if preset:
        return preset
    if (
        name == "action"
        and t == "enum"
        and acc == 1
        and not e.get("endpoint")
        and e.get("description") == "Triggered action (e.g. a button click)"
        and e.get("category") == "diagnostic"
    ):
        return f"e::action([{', '.join(q(v) for v in e['values'])}])"
    a = acc_name(acc)
    if t == "numeric":
        out = f"e::numeric({q(name)}, {a})"
    elif t == "binary":
        out = f"e::binary({q(name)}, {a}, {json.dumps(e['value_on'])}, {json.dumps(e['value_off'])})"
    elif t == "enum":
        out = f"e::enum_({q(name)}, {a}, [{', '.join(q(v) for v in e['values'])}])"
    elif t == "text":
        out = f"e::text({q(name)}, {a})"
    elif t == "composite":
        # a list's item has no property (`new List()` deletes it): the name stands in
        out = f"e::composite({q(name)}, {q(e.get('property', name))}, {a})"
        if e.get("label") and e["label"] != name.replace("_", " ").capitalize():
            out += f".with_label({q(e['label'])})"
        if "description" in e:
            out += f".with_description({q(e['description'])})"
        if "category" in e:
            out += f".with_category({q(e['category'])})"
        for f in e["features"]:
            out += f".with_feature({expose(f)})"
        return out
    elif t == "list":
        out = f"e::list({q(name)}, {a}, {expose(e['item_type'])})"
        for k in ("length_min", "length_max"):
            if k in e:
                out += f".with_{k}({e[k]})"
    else:
        raise ValueError(f"unsupported expose type {t} ({name})")
    auto = name.replace("_", " ").capitalize()
    if e.get("label") and e["label"] != auto:
        out += f".with_label({q(e['label'])})"
    for k, m in [("unit", "with_unit"), ("description", "with_description"), ("category", "with_category")]:
        if k in e:
            out += f".{m}({q(e[k])})"
    if "homeassistant" in e:
        out += f".with_homeassistant({rhai_map(e['homeassistant'])})"
    for k, m in [("value_min", "with_value_min"), ("value_max", "with_value_max"), ("value_step", "with_value_step")]:
        if k in e:
            out += f".{m}({num(e[k])})"
    for p in e.get("presets", []):
        out += f".with_preset({q(p['name'])}, {json.dumps(p['value'])}, {q(p['description'])})"
    # withProperty(): a property other than the name (withEndpoint() postfixes it)
    suffix = f"_{e['endpoint']}" if e.get("endpoint") else ""
    prop = e.get("property", name)
    if prop.endswith(suffix) and prop[: len(prop) - len(suffix)] != name:
        out += f".with_property({q(prop[: len(prop) - len(suffix)])})"
    if e.get("endpoint"):
        out += f".with_endpoint({q(e['endpoint'])})"
    return out
