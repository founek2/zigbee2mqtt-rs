"""Tuya datapoint tables (`meta.tuyaDatapoints`) -> `tuya::datapoints([..])`, with their value
converters (`tuya.valueConverter.*`, `valueConverterBasic.*` calls, inline converters)."""

import json
import re

from ..errors import Unsupported
from ..js import normalize
from ..rhai import q, rhai_map
from ..sources import value_converters
from ..translations.sides import SIDES


def dp_value(v):
    """A lookup value: bool, number, string or tuya::enum_(n)."""
    if isinstance(v, dict) and "tuya_enum" in v:
        return f"tuya::enum_({v['tuya_enum']})"
    if isinstance(v, (bool, int, float)):
        return json.dumps(v)
    if isinstance(v, str):
        return q(v)
    raise Unsupported(f"lookup value {v}")


def js_lookup_table(src):
    """A JS lookup literal `{ OPEN: tuya.enum(0), "6-1": 2, on: true }` -> a Rhai map."""
    body = src.strip()
    if not (body.startswith("{") and body.endswith("}")):
        raise Unsupported(f"lookup function table {body[:40]}")
    parts = []
    for entry in (e.strip() for e in body[1:-1].split(",")):
        if not entry:
            continue
        m = re.fullmatch(r'(?:"([^"]+)"|(\w+)): (.+)', entry)
        if not m:
            raise Unsupported(f"lookup function entry {entry[:40]}")
        key, value = m.group(1) or m.group(2), m.group(3).strip()
        e = re.fullmatch(r"tuya\.enum\((\d+)\)", value)
        if e:
            value = f"tuya::enum_({e.group(1)})"
        elif not re.fullmatch(r"-?\d+(\.\d+)?|true|false|\"[^\"]*\"", value):
            raise Unsupported(f"lookup function value {value[:40]}")
        parts.append(f"{q(key)}: {value}")
    return "#{ " + ", ".join(parts) + " }"


def lookup_function(fn, fallback):
    """`basic.lookup((options, device) => ..)`: `options.invert_cover ? {a} : {b}`, or
    `if (device.manufacturerName === "x" || ..) { return {a}; } return {b};` -> a lookup with
    `when` cases."""
    src = re.sub(r"//[^\n]*", "", fn)
    src = re.sub(r"\s+", " ", src).strip()
    tail = "" if fallback is None else f", fallback: {json.dumps(fallback)}"
    m = re.fullmatch(r"\(?(\w+)\)? => \1\.(\w+) \? (\{[^{}]*\}) : (\{[^{}]*\})", src)
    if m:
        a, b = js_lookup_table(m.group(3)), js_lookup_table(m.group(4))
        return f"#{{ lookup: {b}, when: [#{{ option: {q(m.group(2))}, lookup: {a} }}]{tail} }}"
    m = re.fullmatch(r"\(\w+, (\w+)\) => \{ if \(([^{}]*)\) \{ return (\{[^{}]*\}); \} return (\{[^{}]*\}); \}", src)
    if m:
        names = []
        for term in m.group(2).split(" || "):
            t = re.fullmatch(m.group(1) + r'\.manufacturerName === "([^"]+)"', term.strip())
            if not t:
                raise Unsupported(f"lookup function condition {term[:50]}")
            names.append(t.group(1))
        a, b = js_lookup_table(m.group(3)), js_lookup_table(m.group(4))
        when = f"#{{ device: #{{ manufacturer_name: {json.dumps(names)} }}, lookup: {a} }}"
        return f"#{{ lookup: {b}, when: [{when}]{tail} }}"
    raise Unsupported("value converter basic.lookup function")


def value_converter(c):
    if c is None:
        return "()"
    if not isinstance(c, dict):
        raise Unsupported(f"value converter {c!r}")
    if "vc" in c:
        if c["vc"] not in value_converters():
            raise Unsupported(f"value converter {c['vc']}")
        return q(c["vc"])
    if isinstance(c, dict) and "vc_call" in c:
        name, args = c["vc_call"], c["args"]
        if name == "basic.lookup" and 1 <= len(args) <= 2 and isinstance(args[0], dict) and "fn" not in args[0]:
            # keys quoted: lookup names may be Rhai keywords (default, static, ...)
            table = "#{ " + ", ".join(f"{q(k)}: {dp_value(v)}" for k, v in args[0].items()) + " }"
            if len(args) == 1:
                return f"#{{ lookup: {table} }}"
            if not isinstance(args[1], (str, bool, int, float)):
                raise Unsupported(f"value converter basic.lookup fallback {args[1]!r}")
            return f"#{{ lookup: {table}, fallback: {json.dumps(args[1])} }}"
        if name == "basic.lookup" and 1 <= len(args) <= 2 and isinstance(args[0], dict) and "fn" in args[0]:
            fallback = args[1] if len(args) == 2 else None
            if fallback is not None and not isinstance(fallback, (str, bool, int, float)):
                raise Unsupported(f"value converter basic.lookup fallback {fallback!r}")
            return lookup_function(args[0]["fn"], fallback)
        if name == "thermostatSystemModeAndPresetMap" and len(args) == 1 and set(args[0]) <= {"fromMap", "toMap"}:
            keys = {"deviceMode": "running_mode", "systemMode": "system_mode", "preset": "preset"}

            def state(s):
                if not isinstance(s, dict) or set(s) - set(keys) or not all(isinstance(v, str) for v in s.values()):
                    raise Unsupported(f"value converter thermostatSystemModeAndPresetMap {s!r}")
                return "#{ " + ", ".join(f"{keys[k]}: {q(v)}" for k, v in s.items()) + " }"

            from_map = ", ".join(f"{q(k)}: {state(v)}" for k, v in args[0].get("fromMap", {}).items())
            to_map = ", ".join(f"{q(k)}: {dp_value(v)}" for k, v in args[0].get("toMap", {}).items())
            return f"#{{ mode_map: #{{ from: #{{ {from_map} }}, to: #{{ {to_map} }} }} }}"
        if name == "basic.divideByWithLimits" and len(args) == 3:
            return f"#{{ divide_by_with_limits: {json.dumps(args)} }}"
        if name == "basic.raw" and not args:
            return q("raw")
        if name == "basic.divideBy" and len(args) == 1:
            return f"#{{ divide_by: {json.dumps(args[0])} }}"
        if name == "basic.scale" and len(args) == 4:
            return f"#{{ scale: {json.dumps(args)} }}"
        if name == "basic.multiplyBy" and len(args) == 1:
            return f"#{{ multiply_by: {json.dumps(args[0])} }}"
        if name == "basic.trueFalse" and len(args) == 1:
            n = args[0]["tuya_enum"] if isinstance(args[0], dict) and "tuya_enum" in args[0] else args[0]
            return f"#{{ true_false: {json.dumps(n)} }}"
        if name == "thermostatScheduleDayMultiDPWithTransitionCount" and len(args) <= 1:
            return f"#{{ schedule_day: 0, transitions: {args[0] if args else 4} }}"
        if name == "thermostatScheduleDayMultiDPWithDayNumber" and 1 <= len(args) <= 2:
            n = args[1] if len(args) > 1 else 4
            return f"#{{ schedule_day: {args[0]}, transitions: {n} }}"
        if name == "thermostatSystemModeAndPreset" and len(args) == 1 and args[0] in ("preset", "system_mode", None):
            return f"#{{ system_mode_and_preset: {q(args[0] or 'system_mode')} }}"
        if name == "tv02Preset" and not args:
            return "#{ tv02_preset: true }"
        if name == "static" and len(args) == 1:
            return f"#{{ static_value: {rhai_map(args[0])} }}"
        if name == "phaseVariant2WithPhase" and len(args) == 1:
            return f"#{{ phase_variant2_with_phase: {q(args[0])} }}"
        raise Unsupported(f"value converter {name}")
    # inline converters recognised by their source
    srcs = {side: c[side]["fn"] for side in ("from", "to") if isinstance(c.get(side), dict) and "fn" in c[side]}
    hex_from = "for (let i = 0; i < v.length; i += 4)" in srcs.get("from", "") and 'TextDecoder("utf-8")' in srcs.get(
        "from", ""
    )
    hex_to = "TextEncoder().encode(" in srcs.get("to", "") and 'padStart(4, "0")' in srcs.get("to", "")
    if hex_from and hex_to and set(c) == {"from", "to"}:
        m = re.match(r"\(v, meta, len = (\d+)\)", srcs["to"])
        return f"#{{ hex_utf8: {m.group(1) if m else 'true'} }}"
    # zemismart button names: TextDecoder / TextEncoder, or fromCharCode / charCodeAt pairs
    limit = re.search(r"\.slice\(0, (\d+)\)", srcs.get("to", ""))
    if set(c) == {"from", "to"} and set(srcs) == {"from", "to"} and limit:
        if 'TextDecoder("utf-8")' in srcs["from"] and "new TextEncoder()" in srcs["to"]:
            return f"#{{ utf8_bytes: {limit.group(1)} }}"
        if "String.fromCharCode(code)" in srcs["from"] and "charCodeAt(0)" in srcs["to"]:
            return f"#{{ char_codes: {limit.group(1)} }}"
    # a keyless `from` publishing another converter's value under a key
    keyed = re.fullmatch(
        r"\(v, meta, options, publish\) => \{ return \{ (\w+): tuya\.valueConverter\.(\w+)"
        r"\.from\(v, meta, options, publish\), \}; \}",
        normalize(srcs.get("from", "")),
    )
    if set(c) == {"from"} and keyed and keyed.group(2) in value_converters():
        return f"#{{ from: {q(keyed.group(2))}, result_key: {q(keyed.group(1))} }}"
    if srcs and set(c) <= {"from", "to"} and set(srcs) == set(c):
        sides = {side: inline_side(side, srcs[side]) or SIDES.get(srcs[side]) for side in srcs}
        if all(sides.values()):
            return "#{ " + ", ".join(f"{side}: {v}" for side, v in sides.items()) + " }"
    raise Unsupported("value converter function")


def inline_side(side, src):
    """A single expression inline `from` / `to` that is one side of a converter: `(v) => v`
    (raw), `(v) => v / n` (from of divideBy) or `(v) => v * n` (to of divideBy)."""
    m = re.fullmatch(r"\(?(\w+)\)? => (?:\{\s*return (.*?);?\s*\}|(.*?))", src.strip(), re.S)
    if not m:
        return None
    arg, body = m.group(1), (m.group(2) or m.group(3)).strip()
    if body == arg:
        return q("raw")
    op = "/" if side == "from" else "*"
    n = re.fullmatch(rf"{re.escape(arg)} {re.escape(op)} (\d+(?:\.\d+)?)", body)
    return f"#{{ divide_by: {n.group(1)} }}" if n else None


def tuya_datapoints(table, send_command=None):
    rows = []
    for e in table:
        dp, key = e[0], e[1]
        parts = [str(dp), "()" if key is None else q(key)]
        if len(e) > 2:
            parts.append(value_converter(e[2]))
        if len(e) > 3 and e[3]:
            o, opts = e[3], []
            if set(o) - {"optimistic", "skip"}:
                raise Unsupported(f"datapoint options {sorted(o)}")
            if "optimistic" in o:
                opts.append(f"optimistic: {json.dumps(o['optimistic'])}")
            if "skip" in o:
                if not (isinstance(o["skip"], dict) and "skip" in o["skip"]):
                    raise Unsupported("datapoint skip function")
                opts.append(f"skip: {q(o['skip']['skip'])}")
            parts.append("#{ " + ", ".join(opts) + " }")
        rows.append("[" + ", ".join(parts) + "]")
    options = f", #{{ send_command: {q(send_command)} }}" if send_command else ""
    return "tuya::datapoints([\n            " + ",\n            ".join(rows) + ",\n        ]" + options + ")"
