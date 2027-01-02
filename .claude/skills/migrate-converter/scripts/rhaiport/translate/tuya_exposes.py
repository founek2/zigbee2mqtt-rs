"""`tuya::exposes::*` for herdsman's `tuya.exposes.*` (crates/devices/src/vendors/tuya/exposes.rs).

An expose published like one of them is that call, when the definition's device file calls it
(`tuya.exposes.countdown()` in tuya.js): `tuya::exposes::countdown()`, with the modifiers herdsman
chains (`.withEndpoint("l1")`, `.withAccess(..)`, `.withUnit(..)`, ..). What the entries publish
comes from the fixture js/tuya-exposes.js writes (crates/devices/src/tests/fixtures/tuya_exposes.json,
checked against our Rust by the devices crate's tests); the entries taking a phase are
instantiated from their phase "a" case."""

import json
import re
from functools import cache

from ..paths import ROOT, node_path
from ..sources import herdsman
from .context import current

FIXTURE = ROOT / "crates/devices/src/tests/fixtures/tuya_exposes.json"
DAYS = ["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"]
ACCESS = {1: "access::STATE", 2: "access::SET", 3: "access::STATE_SET", 5: "access::STATE_GET", 7: "access::ALL"}
# herdsman's `.withX(..)` -> the expose's key and our modifier
MODIFIERS = {
    "withAccess": ("access", "with_access"),
    "withDescription": ("description", "with_description"),
    "withUnit": ("unit", "with_unit"),
    "withValueMin": ("value_min", "with_value_min"),
    "withValueMax": ("value_max", "with_value_max"),
    "withValueStep": ("value_step", "with_value_step"),
    "withCategory": ("category", "with_category"),
    "withLabel": ("label", "with_label"),
}


@cache
def chained() -> dict[str, dict[str, str]]:
    """{entry: {expose key: modifier}}: what herdsman's definitions chain after a
    `tuya.exposes.<entry>(..)` (besides `.withEndpoint(..)`). An expose that needs another change
    of an entry is not that entry."""
    out: dict[str, dict[str, str]] = {}
    pat = r"tuya\.exposes\.(\w+)\([^()]*\)((?:\s*\.with\w+\([^()]*\))*)"
    for path in sorted((node_path() / "zigbee-herdsman-converters/dist/devices").glob("*.js")):
        for name, mods in re.findall(pat, path.read_text()):
            for m in re.findall(r"\.(with\w+)\(", mods):
                if m in MODIFIERS:
                    key, rhai = MODIFIERS[m]
                    out.setdefault(name, {})[key] = rhai
    return out


@cache
def cases() -> list[tuple[str, str, list]]:
    """(herdsman name, Rhai function, exposes) of each entry's first case in the fixture (without
    arguments, or of phase "a")."""
    out, seen = [], set()
    for c in json.loads(FIXTURE.read_text()):
        name = c["herdsman"].split("(", 1)[0]
        if name not in seen:
            seen.add(name)
            out.append((name, c["rhai"].split("(", 1)[0].removeprefix("tuya::exposes::"), c["exposes"]))
    return out


def expose_list(items: list, render) -> list[str]:
    """`render` of each expose, seven schedule texts of `scheduleAllDays` as one call."""
    out, i = [], 0
    while i < len(items):
        days = schedule_all_days(items, i)
        if days:
            out.append(days)
            i += 7
        else:
            out.append(render(items[i]))
            i += 1
    return out


@cache
def used(file: str) -> frozenset[str]:
    """The `tuya.exposes.*` a device file calls."""
    return frozenset(re.findall(r"tuya\.exposes\.(\w+)\(", herdsman(f"devices/{file}")))


def label(name: str) -> str:
    """`getLabelFromName`: `power_l1` -> `Power l1`."""
    s = name.replace("_", " ")
    return s[:1].upper() + s[1:]


def with_phase(x: dict, phase: str) -> dict:
    """A phase "a" expose for `phase`: its name, label and description."""
    base = x["name"][: -len("_a")]
    name = f"{base}_{phase}"
    return {
        **x,
        "name": name,
        "property": name,
        "label": label(name),
        "description": x["description"].replace("(phase A)", f"(phase {phase.upper()})"),
    }


def plain(x: dict, suffix: str):
    """`x` without its properties (each its name with the endpoint's suffix, else None)."""
    out = {}
    for k, v in x.items():
        if k == "endpoint":
            continue
        if k == "property":
            if v != x["name"] + suffix:
                return None
            continue
        if k == "features":
            v = [plain(f, suffix) for f in v]
            if None in v:
                return None
        out[k] = v
    return out


def value(k: str, v) -> str:
    if k == "access":
        return ACCESS.get(v, str(v))
    if isinstance(v, str):
        return json.dumps(v, ensure_ascii=False)
    return str(int(v)) if isinstance(v, float) and v.is_integer() else json.dumps(v)


def call(entry: str, rhai: str, args: str, e: dict, x: dict) -> tuple[int, str] | None:
    """`tuya::exposes::<rhai>(args)` and the modifiers that make the entry's expose `x` into `e`,
    with their number."""
    suffix = f"_{e['endpoint']}" if e.get("endpoint") else ""
    got, want = plain(e, suffix), plain(x, "")
    if got is None or want is None:
        return None
    allowed = chained().get(entry, {})
    diff = sorted(k for k in set(got) | set(want) if got.get(k) != want.get(k))
    if any(k not in allowed or k not in got for k in diff):
        return None
    out = f"tuya::exposes::{rhai}({args})"
    out += "".join(f".{allowed[k]}({value(k, got[k])})" for k in diff)
    if suffix:
        out += f".with_endpoint({json.dumps(e['endpoint'])})"
    return len(diff), out


def tuya_expose(e: dict) -> str | None:
    """The `tuya::exposes::*` call publishing `e` (the one with the fewest modifiers), if its
    device file uses that entry."""
    names = used(current().file)
    found: list[tuple[int, str]] = []
    for name, rhai, xs in cases():
        if name not in names or len(xs) != 1:
            continue
        x = xs[0]
        if name == "energyFlowWithPhase":
            match = energy_flow(rhai, e, x)
        elif name.endswith("WithPhase"):
            match = phased(name, rhai, e, x)
        elif name == "frostProtection":
            match = frost_protection(rhai, e, x)
        else:
            match = call(name, rhai, "", e, x)
        if match:
            found.append(match)
    return min(found)[1] if found else None


def phased(name: str, rhai: str, e: dict, x: dict) -> tuple[int, str] | None:
    """`<x>WithPhase(phase)`: the name's suffix (`power_l1`), without `_` (`power_factor_a` is
    `powerFactorWithPhase`'s)."""
    base = x["name"][: -len("_a")]
    phase = e.get("name", "").removeprefix(base + "_")
    if phase == e.get("name") or not re.fullmatch(r"[A-Za-z0-9]+", phase):
        return None
    return call(name, rhai, json.dumps(phase), e, with_phase(x, phase))


def energy_flow(rhai: str, e: dict, x: dict) -> tuple[int, str] | None:
    """`energyFlowWithPhase(phase, more)`: `consuming`, `producing`, then `more`."""
    m = re.fullmatch(r"energy_flow_(\w+)", e.get("name", ""))
    values = e.get("values", [])
    if not m or values[:2] != ["consuming", "producing"]:
        return None
    phase, more = m.group(1), values[2:]
    want = {**with_phase({**x, "name": "energy_flow_a"}, phase), "values": values}
    return call("energyFlowWithPhase", rhai, f"{json.dumps(phase)}, {json.dumps(more, ensure_ascii=False)}", e, want)


def frost_protection(rhai: str, e: dict, x: dict) -> tuple[int, str] | None:
    """`frostProtection(extraNote = "")`: the note ends the description."""
    base, desc = x["description"], e.get("description", "")
    if not desc.startswith(base):
        return None
    note = desc[len(base) :]
    args = json.dumps(note, ensure_ascii=False) if note else ""
    return call("frostProtection", rhai, args, e, {**x, "description": desc})


def schedule_all_days(items: list, i: int) -> str | None:
    """`...tuya.exposes.scheduleAllDays(access, example)`: seven texts from `items[i]`."""
    if "scheduleAllDays" not in used(current().file) or len(items) < i + 7:
        return None
    first = items[i]
    m = re.fullmatch(r'Schedule for monday, example: "(.*)"', first.get("description", ""))
    if not m:
        return None
    example, access = m.group(1), first.get("access")
    for day, x in zip(DAYS, items[i : i + 7], strict=True):
        want = {
            "name": f"schedule_{day}",
            "label": label(f"schedule_{day}"),
            "access": access,
            "type": "text",
            "property": f"schedule_{day}",
            "description": f'Schedule for {day}, example: "{example}"',
        }
        if x != want:
            return None
    return f"tuya::exposes::schedule_all_days({value('access', access)}, {json.dumps(example, ensure_ascii=False)})"
