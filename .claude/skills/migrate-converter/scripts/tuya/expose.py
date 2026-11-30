"""Rhai for a herdsman expose (JSON as published): an `e::<preset>()` when the expose is one of
the presets `src/devices/script/modules/expose.rs` maps, `e::numeric/binary/enum_/text/composite`
with modifiers otherwise."""
import json, os, re, subprocess

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.abspath(os.path.join(HERE, *[".."] * 5))


def q(s):
    return json.dumps(s, ensure_ascii=False)


def num(v):
    return str(v) if not (isinstance(v, float) and v.is_integer()) else str(int(v))


def _presets():
    """{rhai preset name: herdsman expose JSON} for the argument-less presets (needs NODE_PATH)."""
    rs = open(os.path.join(REPO, "src/devices/script/modules/expose.rs")).read()
    names = re.findall(r'"(\w+)" => presets::', rs)
    names = [n + "_" if n == "switch" else n for n in names]
    out = subprocess.check_output(["node", os.path.join(HERE, "presets.js"), *names])
    return json.loads(out)


PRESETS = _presets()
ACCESS = {1: "access::STATE", 2: "access::SET", 3: "access::STATE_SET", 5: "access::STATE_GET", 7: "access::ALL"}

def acc_name(a): return ACCESS.get(a, str(a))

def from_preset(e):
    """e::<preset>() plus modifiers when the expose is a preset with other access / description /
    category / endpoint."""
    strip = lambda x: {k: v for k, v in x.items() if k not in ("endpoint", "property")}
    for key, p in PRESETS.items():
        if p.get("name") != e.get("name") or p.get("type") != e.get("type"): continue
        diff = {k for k in set(strip(p)) | set(strip(e)) if strip(p).get(k) != strip(e).get(k)}
        if not diff <= {"access", "description", "category"}: continue
        call = "e::" + (key if "(" in key else key + "()")
        if "access" in diff: call += f".with_access({acc_name(e['access'])})"
        if "description" in diff: call += f".with_description({q(e['description'])})"
        if "category" in diff:
            if "category" not in e: continue
            call += f".with_category({q(e['category'])})"
        if e.get("endpoint"): call += f".with_endpoint({q(e['endpoint'])})"
        return call
    return None

def light(e):
    """e::light() with the modifiers that give its features; anything else is unsupported."""
    out = "e::light()"
    feats = [f["name"] for f in e["features"]]
    if feats[:1] != ["state"]:
        raise ValueError(f"light features {feats}")
    by = {f["name"]: f for f in e["features"]}
    i = 1
    for f in feats[1:]:
        if f == "brightness":
            out += ".with_brightness()"
        elif f in ("min_brightness", "max_brightness"):
            out += f".with_{f}()"
        elif f in ("color_temp", "color_temp_startup"):
            out += f".with_{f}([{by[f]['value_min']}, {by[f]['value_max']}])"
        elif f in ("color_xy", "color_hs"):
            out += f".with_color([{q(f[-2:])}])"
        else:
            raise ValueError(f"light feature {f}")
    for f in e["features"]:
        if f.get("access", 7) != 7:
            out += f".set_access({q(f['name'])}, {acc_name(f['access'])})"
    if e.get("endpoint"):
        out += f".with_endpoint({q(e['endpoint'])})"
    return out


def expose(e):
    t = e["type"]
    if t == "light":
        return light(e)
    if t == "switch":
        out = "e::switch_()"
        state = e["features"][0]
        if [f["name"] for f in e["features"]] != ["state"] or state.get("description") != "On/off state of the switch":
            raise ValueError(f"switch features {[f.get('description') for f in e['features']]}")
        if "description" in e: out += f".with_description({q(e['description'])})"
        if state["access"] != 7: out += f".set_access(\"state\", {acc_name(state['access'])})"
        if e.get("endpoint"): out += f".with_endpoint({q(e['endpoint'])})"
        return out
    name, acc = e["name"], e["access"]
    preset = from_preset(e)
    if preset: return preset
    if name == "action" and t == "enum" and acc == 1 and not e.get("endpoint") and e.get("description") == "Triggered action (e.g. a button click)" and e.get("category") == "diagnostic":
        return f"e::action([{', '.join(q(v) for v in e['values'])}])"
    a = acc_name(acc)
    if t == "numeric": out = f"e::numeric({q(name)}, {a})"
    elif t == "binary": out = f"e::binary({q(name)}, {a}, {json.dumps(e['value_on'])}, {json.dumps(e['value_off'])})"
    elif t == "enum": out = f"e::enum_({q(name)}, {a}, [{', '.join(q(v) for v in e['values'])}])"
    elif t == "text": out = f"e::text({q(name)}, {a})"
    elif t == "composite":
        out = f"e::composite({q(name)}, {q(e['property'])}, {a})"
        if "description" in e: out += f".with_description({q(e['description'])})"
        if "category" in e: out += f".with_category({q(e['category'])})"
        for f in e["features"]: out += f".with_feature({expose(f)})"
        return out
    else: raise SystemExit(f"unsupported expose type {t} ({name})")
    auto = name.replace("_", " ").capitalize()
    if e.get("label") and e["label"] != auto: out += f".with_label({q(e['label'])})"
    for k, m in [("unit", "with_unit"), ("description", "with_description"), ("category", "with_category")]:
        if k in e: out += f".{m}({q(e[k])})"
    for k, m in [("value_min", "with_value_min"), ("value_max", "with_value_max"), ("value_step", "with_value_step")]:
        if k in e: out += f".{m}({num(e[k])})"
    for p in e.get("presets", []):
        out += f".with_preset({q(p['name'])}, {json.dumps(p['value'])}, {q(p['description'])})"
    if e.get("endpoint"): out += f".with_endpoint({q(e['endpoint'])})"
    return out
