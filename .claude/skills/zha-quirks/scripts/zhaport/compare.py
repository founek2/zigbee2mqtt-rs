"""ZHA's features next to zigbee2mqtt's (or a Rhai script's), joined by what they read or write."""

from __future__ import annotations

import json
import re
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

from .zha import Feature


@dataclass
class Row:
    key: tuple[Any, ...]
    zha: list[Feature] = field(default_factory=list)
    other: list[Feature] = field(default_factory=list)
    notes: list[str] = field(default_factory=list)

    @property
    def status(self) -> str:
        if self.zha and self.other:
            if self.notes:
                return "differs"
            # ZHA shows a datapoint through a standard cluster: its entity isn't in the quirk
            return "by hand" if all(f.kind == "mapped" for f in self.zha) else "same"
        if self.zha:
            return "only ZHA"
        # ZHA makes the entities of standard clusters itself, without a quirk
        standard = self.key[0] == "zcl" and isinstance(self.key[1], int) and self.key[1] < 0xFC00
        return "standard" if standard else "only other"


def join(zha: list[Feature], other: list[Feature]) -> list[Row]:
    """One row per key, in ZHA's order, then the other side's keys ZHA lacks."""
    rows: dict[tuple[Any, ...], Row] = {}
    for f in zha:
        rows.setdefault(f.key, Row(f.key)).zha.append(f)
    for f in other:
        rows.setdefault(f.key, Row(f.key)).other.append(f)
    for row in rows.values():
        if row.zha and row.other:
            row.notes = differences(row.zha, row.other)
    return sorted(rows.values(), key=sort_key)


def sort_key(row: Row) -> tuple[Any, ...]:
    kind = ORDER.index(row.key[0]) if row.key[0] in ORDER else len(ORDER)
    return (kind, *((0, p, "") if isinstance(p, int) else (1, 0, str(p)) for p in row.key[1:]))


ORDER = ["dp", "zcl", "name", "cmd", "event"]


UNITS = {
    "°C": "°C",
    "℃": "°C",
    "lx": "lx",
    "%": "%",
    "s": "s",
    "min": "min",
    "h": "h",
    "W": "W",
    "V": "V",
    "mV": "mV",
    "A": "A",
    "mA": "mA",
    "kWh": "kWh",
    "ppm": "ppm",
    "hPa": "hPa",
    "µg/m³": "µg/m³",
}


def differences(zha: list[Feature], other: list[Feature]) -> list[str]:
    """What the two sides do differently with the same attribute or datapoint."""
    notes = []
    a = next((f for f in zha if f.kind != "mapped"), zha[0])
    b = other[0]
    if a.kind == "mapped":
        return notes
    ua, ub = UNITS.get(a.unit or "", a.unit), UNITS.get(b.unit or "", b.unit)
    if ua and ub and ua != ub:
        notes.append(f"unit {a.unit} / {b.unit}")
    elif ua and not ub and b.kind == "numeric":
        notes.append(f"unit {a.unit} / none")
    if not same_kind(a.kind, b.kind):
        notes.append(f"kind {a.kind} / {b.kind}")
    fa, fb = factor_of(a), factor_of(b)
    if fa is not None and fb is not None and abs(fa - fb) > 1e-9 * max(abs(fa), abs(fb)):
        notes.append(f"scale ×{fa:g} / ×{fb:g}")
    if a.range and b.range and not same_range(a.range, b.range):
        notes.append(f"range {fmt_range(a.range)} / {fmt_range(b.range)}")
    if a.values and b.values and a.kind == b.kind:
        va = {raw(v) for v in a.values.values() if v is not None}
        vb = {raw(v) for v in b.values.values() if v is not None}
        if va and vb and va != vb:
            notes.append(f"raw values {sorted(va, key=str)} / {sorted(vb, key=str)}")
        elif not (va and vb) and len(a.values) != len(b.values):
            notes.append(f"{len(a.values)} / {len(b.values)} values")
    if a.access and b.access and set(a.access) != set(b.access):
        notes.append(f"access {a.access} / {b.access}")
    return notes


COMPOSITE = {"climate", "switch", "light", "cover", "lock", "fan", "composite", "?"}


def same_kind(a: str, b: str) -> bool:
    """Kinds that show the same thing: a ZHA button is zigbee2mqtt's write-only enum (`RESET`);
    a composite expose (climate, ..) holds features of any kind."""
    return a == b or {a, b} == {"button", "enum"} or bool({a, b} & COMPOSITE)


def factor_of(f: Feature) -> float | None:
    """A side's scale, None when unknown (a Tuya converter that is code, an extend that scales
    inside, as `battery` halves the percentage)."""
    return f.factor


def same_range(a: tuple[Any, Any, Any], b: tuple[Any, Any, Any]) -> bool:
    """Equal where both give a bound; an open one (None) matches any."""
    return all(x is None or y is None or abs(x - y) < 1e-9 for x, y in zip(a, b, strict=True))


def raw(v: Any) -> Any:
    """A raw value as a set member: herdsman's `tuya.enum(n)` (`{"enum": n}`, dump.js) is `n`,
    another structure its JSON."""
    if isinstance(v, dict):
        if set(v) == {"enum"}:
            return v["enum"]
        return json.dumps(v, sort_keys=True)
    if isinstance(v, list):
        return json.dumps(v)
    return v


def fmt_range(r: tuple[Any, Any, Any]) -> str:
    lo, hi, step = r
    text = f"{'' if lo is None else f'{lo:g}'}..{'' if hi is None else f'{hi:g}'}"
    return text + (f" step {step:g}" if step is not None else "")


def key_text(key: tuple[Any, ...]) -> str:
    kind = key[0]
    if kind == "dp":
        return f"dp {key[1]}"
    if kind == "zcl":
        attr = key[2]
        return (
            f"0x{key[1]:04x}/{f'0x{attr:04x}' if isinstance(attr, int) else attr}"
            if isinstance(key[1], int)
            else f"{key[1]}/{attr}"
        )
    if kind == "cmd":
        return f"0x{key[1]:04x} {key[2]}"
    if kind == "event":
        return f"0x{key[1]:04x} events"
    if kind == "name":
        return f"`{key[1]}`"
    return str(key)


def feature_text(f: Feature) -> str:
    parts = [f.name or "?", f.kind]
    if f.access:
        parts.append(f.access)
    if f.unit:
        parts.append(f.unit)
    if f.factor not in (None, 1):
        parts.append(f"×{f.factor:g}")
    if f.range:
        parts.append(fmt_range(f.range))
    if f.values:
        parts.append(
            "{"
            + ", ".join(f"{k}={v}" if v is not None else str(k) for k, v in list(f.values.items())[:8])
            + ("…" if len(f.values) > 8 else "")
            + "}"
        )
    if f.endpoint not in (None, 1):
        parts.append(f"ep {f.endpoint}")
    return " ".join(str(p) for p in parts)


def render(rows: list[Row], other_name: str) -> str:
    """A markdown table: what, ZHA, the other side, and what differs. The first column: `=` the
    same, `≠` different, `?` ZHA maps a datapoint to a standard cluster (compare by hand), `Z`
    only ZHA, `2` only the other side, `s` only the other side but on a standard cluster, whose
    entities ZHA makes without a quirk."""
    lines = [f"| | What | ZHA | {other_name} | Differs |", "|---|---|---|---|---|"]
    mark = {"same": "=", "differs": "≠", "by hand": "?", "only ZHA": "Z", "only other": "2", "standard": "s"}
    for row in rows:
        zha = "<br>".join(feature_text(f) + (f" — {f.detail}" if f.detail else "") for f in row.zha)
        other = "<br>".join(feature_text(f) + (f" — {f.detail}" if f.detail else "") for f in row.other)
        lines.append(
            f"| {mark[row.status]} | {key_text(row.key)} | {esc(zha)} | {esc(other)} | {esc('; '.join(row.notes))} |"
        )
    return "\n".join(lines)


def esc(text: str) -> str:
    return text.replace("|", "\\|")


DP_IN_SCRIPT = re.compile(r"\[\s*(\d+)\s*,\s*\"([A-Za-z0-9_]+)\"")


def script_features(script: Path, definition: dict[str, Any]) -> list[Feature]:
    """A Rhai script's features, for a device zigbee2mqtt doesn't have: its Tuya datapoints
    (`[dp, "name", ..]`) with their exposes, and its other exposes keyed by name (ZHA's entity
    names are matched to them in `match_by_name`)."""
    exposes = {x.get("property") or x.get("name"): x for x in flat(definition.get("exposes") or [])}
    text = script.read_text()
    out = []
    taken = set()
    for dp, name in DP_IN_SCRIPT.findall(text):
        x = exposes.get(name, {})
        taken.add(name)
        out.append(
            Feature(
                key=("dp", int(dp)),
                name=name,
                kind=x.get("type", "?"),
                unit=x.get("unit"),
                range=_range(x),
                detail="script",
            )
        )
    for name, x in exposes.items():
        if name in taken or name == "linkquality":
            continue
        out.append(
            Feature(
                key=("name", name),
                name=name,
                kind=x.get("type", "?"),
                unit=x.get("unit"),
                range=_range(x),
                detail="expose",
            )
        )
    return out


def flat(exposes: list[Any]) -> list[dict[str, Any]]:
    """Exposes with the features of composite ones (a switch, a light) in their place."""
    out = []
    for x in exposes:
        if not isinstance(x, dict):
            continue
        if x.get("features") and not x.get("property"):
            out += flat(x["features"])
        else:
            out.append(x)
    return out


def _range(x: dict[str, Any]) -> tuple[Any, Any, Any] | None:
    if not any(k in x for k in ("value_min", "value_max", "value_step")):
        return None
    return (x.get("value_min"), x.get("value_max"), x.get("value_step"))


def match_by_name(zha: list[Feature], ours: list[Feature]) -> None:
    """Gives ZHA's ZCL features the key of our expose of the same name (snake case, with and
    without the endpoint), so that they join; a script's ZCL attributes aren't read."""
    names = {f.name for f in ours if f.key[0] == "name"}
    for f in zha:
        if f.key[0] in ("zcl", "cmd", "event"):
            candidates = [snake(f.name), snake(str(f.extra.get("attribute") or ""))]
            hit = next((c for c in candidates if c in names), None)
            if hit:
                f.key = ("name", hit)


def snake(text: str) -> str:
    text = re.sub(r"(?<=[a-z0-9])([A-Z])", r"_\1", text)
    return re.sub(r"[^a-z0-9]+", "_", text.lower()).strip("_")
