"""Converters of extend arguments: herdsman's value -> its Rhai, raising Unsupported for a value
without one. The argument tables of `generic` and the vendor extends use them."""

import json
import re
from collections.abc import Callable
from typing import Any

from ...errors import Unsupported
from ...rhai import plain, q
from ...translations.parses import PARSES
from ...translations.scales import SCALES
from ...translations.validates import VALIDATES

# herdsman option -> (Rhai key, converter of its value); key None: a value only validated (the
# default), a converter returning None: the default after all (left out)
ArgTable = dict[str, tuple[str | None, Callable[[Any], str | None]]]


def zone_status_reporting(v):
    """`zoneStatusReporting: true | {min, max, change}`"""
    if isinstance(v, bool):
        return json.dumps(v)
    if isinstance(v, dict) and set(v) <= {"min", "max", "change"}:
        return "#{ " + ", ".join(f"{k}: {json.dumps(x)}" for k, x in v.items()) + " }"
    raise Unsupported(f"m.iasZoneAlarm zoneStatusReporting {v}")


def reporting_value(v):
    # `reporting: null` overrides the default and is falsy like false (`if (reporting)`)
    if v is False or v is None:
        return "false"
    # `{...config, attribute}`: an `attribute` in the config is overridden by the extend's
    if isinstance(v, dict):
        v = {k: x for k, x in v.items() if k != "attribute"}
    if isinstance(v, dict) and set(v) <= {"min", "max", "change"}:
        # `change: null` is kept: herdsman sends and records it as null
        return "#{ " + ", ".join(f"{k}: {'()' if x is None else json.dumps(x)}" for k, x in v.items()) + " }"
    raise Unsupported(f"reporting {v}")


def attribute_value(v):
    if isinstance(v, str):
        return q(v)
    if isinstance(v, dict) and set(v) <= {"ID", "type"} and "ID" in v:
        return f"#{{ id: {v['ID']}" + (f", type: {v['type']}" if "type" in v else "") + " }"
    raise Unsupported(f"attribute {v}")


def lookup_value(v):
    if not isinstance(v, dict) or any(not isinstance(x, (int, float, bool)) for x in v.values()):
        raise Unsupported("lookup values")
    return "[" + ", ".join(f"[{q(k)}, {json.dumps(x)}]" for k, x in v.items()) + "]"


def manufacturer_value(v):
    if not isinstance(v, dict) or set(v) != {"manufacturerCode"}:
        raise Unsupported(f"zigbeeCommandOptions {v}")
    return str(v["manufacturerCode"])


def access_value(v):
    if not isinstance(v, str):
        raise Unsupported(f"access {v}")
    return q(v)


def voltage_curve(v):
    if isinstance(v, dict) and set(v) == {"min", "max"}:
        return f"#{{ min: {v['min']}, max: {v['max']} }}"
    if isinstance(v, dict) and set(v) == {"min", "max", "vOffset"}:
        return f"#{{ min: {v['min']}, max: {v['max']}, v_offset: {v['vOffset']} }}"
    if v in ("3V_1500_2800", "3V_2100"):
        return q(v)
    raise Unsupported(f"voltageToPercentage {v}")


def validate_value(v):
    """`validate: (value) => {..}` of `m.text`: its hand translation (translations.validates)."""
    rhai = VALIDATES.get(v.get("fn", "")) if isinstance(v, dict) else None
    if rhai is None:
        raise Unsupported("m.text validate")
    return rhai


def parse_value(v):
    """`parse: (msg, attr) => ..` of `m.actionEnumLookup`: its hand translation (translations.parses)."""
    rhai = PARSES.get(v.get("fn", "")) if isinstance(v, dict) else None
    if rhai is None:
        raise Unsupported("m.actionEnumLookup parse")
    return rhai


def manufacturer_zone_attributes(v):
    keys = {
        "name": "name",
        "bit": "bit",
        "valueOn": "value_on",
        "valueOff": "value_off",
        "description": "description",
        "entityCategory": "entity_category",
    }
    if not isinstance(v, list) or any(not isinstance(a, dict) or set(a) - set(keys) for a in v):
        raise Unsupported(f"iasZoneAlarm manufacturerZoneAttributes {str(v)[:60]}")
    return (
        "[" + ", ".join("#{ " + ", ".join(f"{keys[k]}: {json.dumps(x)}" for k, x in a.items()) + " }" for a in v) + "]"
    )


def illuminance_scale(v):
    """`scale: (v) => v` or `scale: 1` (the attribute is lux already) → `scale: "raw"`; another
    function → its closure (translations.scales)."""
    if v == 1 and not isinstance(v, bool):
        return q("raw")
    if isinstance(v, dict) and re.fullmatch(r"\((\w+)\)\s*=>\s*\1", v.get("fn", "").strip()):
        return q("raw")
    if isinstance(v, dict) and SCALES.get(v.get("fn", "")):
        return SCALES.get(v["fn"])
    raise Unsupported(f"m.illuminance scale {str(v)[:60]}")


def numeric_scale(v):
    """A number as it is; a function of a read-only numeric → its closure (translations.scales)."""
    if isinstance(v, dict):
        if "fn" in v and SCALES.get(v["fn"]):
            return SCALES.get(v["fn"])
        raise Unsupported(f"m.numeric scale {str(v)[:60]}")
    return plain(v)


def ias_endpoint_id(v):
    if not isinstance(v, int):
        raise Unsupported(f"iasZoneAlarm endpointId {v!r}")
    return json.dumps(v)


def one_of(what: str, allowed: tuple[str, ...]):
    """A string of `allowed`, quoted; another value is unsupported (`<what> <value>`)."""

    def convert(v):
        if v not in allowed:
            raise Unsupported(f"{what} {v}")
        return q(v)

    return convert
