"""herdsman predicates (functions of the device, the manufacturer name or the entity) ->
the condition maps the native building blocks take."""

import json
import re

from ..errors import Unsupported
from ..js import split_top
from ..rhai import q


def _all_match(pattern: str, terms: list[str]) -> list[re.Match[str]] | None:
    """The match of each term (stripped), or None when one doesn't match."""
    matches = [m for m in (re.fullmatch(pattern, t.strip()) for t in terms) if m is not None]
    return matches if len(matches) == len(terms) else None


def predicate(fn):
    """`(m) => [..].includes(m)` / `!..` / `m === ".."` -> #{ if_manufacturer / unless_manufacturer }"""
    src = re.sub(r"\s+", " ", fn)
    m = re.fullmatch(r"\(?(\w+)\)? => (!?)\[([^\]]*)\]\.includes\(\1\)", src)
    if m:
        names = re.findall(r'"([^"]+)"', m.group(3))
        key = "unless_manufacturer" if m.group(2) else "if_manufacturer"
        return f"#{{ {key}: [{', '.join(q(n) for n in names)}] }}"
    # `m === "a" || m === "b"` / `m !== "a" && m !== "b"`
    m = re.fullmatch(r"\(?(\w+)\)? => (.*)", src)
    if m:
        arg, body = m.group(1), m.group(2)
        for op, sep, key in (("===", " || ", "if_manufacturer"), ("!==", " && ", "unless_manufacturer")):
            terms = _all_match(rf'{arg} {op} "([^"]+)"', body.split(sep))
            if terms:
                return f"#{{ {key}: [{', '.join(q(t.group(1)) for t in terms)}] }}"
    raise Unsupported(f"predicate {src[:80]}")


DEVICE_FIELDS = {
    "manufacturerName": "manufacturer_name",
    "applicationVersion": "app_version",
    "softwareBuildID": "sw_build_id",
}


def includes_clause(term):
    """`[..].includes(device.x)` / `device.x === v` -> (key, values)"""
    m = re.fullmatch(
        r'device\??\.(manufacturerName|applicationVersion|softwareBuildID) === ("(?:[^"\\]|\\.)*"|\d+)', term.strip()
    )
    if m:
        return DEVICE_FIELDS[m.group(1)], [json.loads(m.group(2))]
    m = re.fullmatch(
        r"\[([^\]]*)\]\.includes\(device\.(manufacturerName|applicationVersion|softwareBuildID)\)", term.strip()
    )
    if not m:
        raise Unsupported(f"device predicate term {term[:60]}")
    key = {
        "manufacturerName": "manufacturer_name",
        "applicationVersion": "app_version",
        "softwareBuildID": "sw_build_id",
    }[m.group(2)]
    return key, [json.loads(x) for x in re.findall(r'"(?:[^"\\]|\\.)*"|\d+', m.group(1))]


def device_condition(fn):
    """`(device) => [..].includes(device.x) && .. || ..` -> a device condition map"""
    src = re.sub(r"\s+", " ", fn)
    body = re.sub(r"^\(?device\)? => ", "", src).strip()
    if body.startswith("(") and body.endswith(")") and len(split_top(body, " || ")) == 1 and body.count("(") == 1:
        body = body[1:-1]
    # `device.x !== v && device.x !== w`: none of them
    terms = _all_match(
        r'device\??\.(manufacturerName|applicationVersion|softwareBuildID) !== ("(?:[^"\\]|\\.)*"|\d+)',
        split_top(body, " && "),
    )
    if terms and len({t.group(1) for t in terms}) == 1:
        values = [json.loads(t.group(2)) for t in terms]
        return f"#{{ {DEVICE_FIELDS[terms[0].group(1)]}: {json.dumps(values)}, not: true }}"
    maps = []
    for term in split_top(body, " || "):
        t = term.strip()
        if t.startswith("(") and t.endswith(")"):
            t = t[1:-1]
        # `device && ..`: herdsman always passes a device
        parts = [includes_clause(p) for p in split_top(t, " && ") if p.strip() != "device"]
        fields: dict[str, list] = {}
        for k, v in parts:
            fields.setdefault(k, []).extend(v)
        entries = [f"{k}: {json.dumps(v)}" for k, v in fields.items()]
        if len(parts) > 1:
            entries.append("all: true")
        maps.append("#{ " + ", ".join(entries) + " }")
    if len(maps) == 1:
        return maps[0]
    # a plain OR of single-field terms is one map (any field matches)
    return "#{ any: [" + ", ".join(maps) + "] }"


def entity_manufacturer_condition(fn):
    """`(e) => e.getDevice().manufacturerName === "a" || ...` -> a device condition map"""
    src = re.sub(r"//[^\n]*", "", fn)
    src = re.sub(r"\s+", " ", src).strip()
    body = re.sub(r"^\(?e\)? => ", "", src)
    names = []
    for term in split_top(body, " || "):
        m = re.fullmatch(r'e\.getDevice\(\)\.manufacturerName === "([^"]+)"', term.strip())
        if not m:
            raise Unsupported(f"meta predicate term {term[:60]}")
        names.append(m.group(1))
    return "#{ manufacturer_name: " + json.dumps(names) + " }"


def entity_condition(fn):
    """A definition meta function of the entity's device -> a device condition map:
    `(entity) => !!entity.getDevice().getEndpoint(12)`, and
    `(entity) => !entity.getDevice().getEndpoint(1).inputClusters.includes(2821)`."""
    src = re.sub(r"\s+", " ", fn).strip()
    m = re.fullmatch(r"\(?(\w+)\)? => !!\1\.getDevice\(\)\.getEndpoint\((\d+)\)", src)
    if m:
        return f"#{{ endpoint: [{m.group(2)}] }}"
    m = re.fullmatch(
        r"\(?(\w+)\)? => (!?)\1\.getDevice\(\)\.getEndpoint\((\d+)\)\.inputClusters\.includes\((\d+)\)", src
    )
    if m:
        neg = "not: true, " if m.group(2) else ""
        return f"#{{ {neg}input_cluster: [[{m.group(3)}, {m.group(4)}]] }}"
    raise Unsupported(f"meta function {src[:60]}")


def value_or_predicate(v) -> str:
    """A plain value, or a manufacturer predicate (`{"fn": ..}`)."""
    if isinstance(v, dict) and "fn" in v:
        return predicate(v["fn"])
    return json.dumps(v)
