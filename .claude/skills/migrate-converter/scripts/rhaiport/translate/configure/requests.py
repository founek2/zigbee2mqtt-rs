"""ZCL requests of a configure (or poll) function -> `zcl::*` actions."""

import json
import re

from ... import sources
from ...errors import Unsupported
from ...js import js_obj
from ...rhai import indent, q
from ..context import current

# herdsman's data type IDs -> the names `zcl::write` takes
DATA_TYPES = {
    0x10: "bool",
    0x18: "bitmap8",
    0x19: "bitmap16",
    0x1B: "bitmap32",
    0x20: "uint8",
    0x21: "uint16",
    0x22: "uint24",
    0x23: "uint32",
    0x28: "int8",
    0x29: "int16",
    0x2A: "int24",
    0x2B: "int32",
    0x30: "enum8",
    0x31: "enum16",
    0x39: "single",
    0x42: "char_str",
}
MAGIC = "tuya::configure_magic_packet()"


def cluster_table(cluster):
    """herdsman's cluster table entry, with the definition's custom attributes."""
    return current().cluster(cluster)


def cluster_attribute(cluster, attr):
    """herdsman's cluster table entry of a named attribute (herdsman's clusters and the
    definition's custom ones)."""
    c = cluster_table(cluster)
    if c is None:
        raise Unsupported(f"configure: cluster {cluster} not in herdsman's table")
    a = c.get("attributes", {}).get(attr)
    if a is None:
        raise Unsupported(f"configure: attribute {cluster}.{attr}")
    return a


def reporting_item(cluster, r):
    """`(attribute, min, max, change)` of one `endpoint.configureReporting` record: an attribute
    by name, or herdsman's `{ID, type}` as `#{ id, type }` (sent with that type)."""
    keys = {"attribute", "minimumReportInterval", "maximumReportInterval", "reportableChange"}
    if not isinstance(r, dict) or set(r) != keys:
        raise Unsupported(f"configure: configureReporting record {r!r}"[:110])
    a = r["attribute"]
    if isinstance(a, dict) and set(a) == {"ID", "type"} and isinstance(a["ID"], int) and a["type"] in DATA_TYPES:
        attribute = f"#{{ id: {a['ID']:#06x}, type: {q(DATA_TYPES[a['type']])} }}"
    elif isinstance(a, str):
        cluster_attribute(cluster, a)
        attribute = q(a)
    else:
        raise Unsupported(f"configure: configureReporting record {r!r}"[:110])
    change = r["reportableChange"]
    if change is None:  # Node's Buffer writes `null` as 0
        change = 0
    if not isinstance(change, (int, float)):
        raise Unsupported(f"configure: reportableChange {change!r}")
    return attribute, r["minimumReportInterval"], r["maximumReportInterval"], change


def configure_reporting(cluster, records, options, ep):
    """`zcl::report` of `endpoint.configureReporting(cluster, records, options)`: one frame,
    with a list of items for several records."""
    o = zcl_options(options, "report")
    if ep is not None:
        o.append(f"endpoint: {ep}")
    opts = f", #{{ {', '.join(o)} }}" if o else ""
    items = [reporting_item(cluster, r) for r in records]
    if not items:
        raise Unsupported("configure: configureReporting without records")
    if len(items) == 1:
        attr, mn, mx, change = items[0]
        return f"zcl::report({q(cluster)}, {attr}, {mn}, {mx}, {change}{opts})"
    lines = "".join(f"\n    #{{ attribute: {a}, min: {mn}, max: {mx}, change: {ch} }}," for a, mn, mx, ch in items)
    return f"zcl::report({q(cluster)}, [{lines}\n]{opts})"


def request_options(src):
    """A JS literal of herdsman's request options (`{ manufacturerCode: Zcl.ManufacturerCode.X,
    sendPolicy: "immediate" }`) as a dict, the manufacturer code as its number."""
    src = re.sub(
        r"zigbee_herdsman_1\.Zcl\.ManufacturerCode\.(\w+)", lambda m: sources.manufacturer_code(m.group(1)), src
    )
    return js_obj(src)


def zcl_options(options, kind):
    """The Rhai options (`key: value` strings) of herdsman's request options for a `read`,
    `write` or `report`. `disableDefaultResponse: true` is herdsman's default for these global
    commands, so it changes nothing; anything without a Rhai form is unsupported."""
    o = []
    for k, v in options.items():
        if k == "manufacturerCode" and isinstance(v, int):
            o.append(f"manufacturer_code: {v:#06x}")
        elif k == "sendPolicy" and isinstance(v, str):
            o.append(f"send_policy: {q(v)}")
        elif k == "disableRecovery" and isinstance(v, bool):
            if v:
                o.append("disable_recovery: true")
        elif k == "profileId" and isinstance(v, int):
            o.append(f"profile: {v:#06x}")
        elif k == "disableResponse" and isinstance(v, bool) and kind in ("write", "command"):
            o.append(f"disable_response: {str(v).lower()}")
        elif k == "disableDefaultResponse" and isinstance(v, bool) and kind == "command":
            # a cluster specific command asks for a default response unless told otherwise
            if v:
                o.append("disable_default_response: true")
        elif k == "disableDefaultResponse" and v is True:
            continue
        else:
            raise Unsupported(f"configure: {kind} option {k}")
    return o


def write_attributes(cluster, attrs, options, ep):
    """`zcl::write`s of `endpoint.write(cluster, {attr: value | {value, type}}, options)`."""
    if cluster_table(cluster) is None:
        raise Unsupported(f"configure: cluster {cluster} not in herdsman's table")
    o = zcl_options(options, "write")
    if ep is not None:
        o.append(f"endpoint: {ep}")
    opts = f", #{{ {', '.join(o)} }}" if o else ""
    lines = []
    key: int | str
    for attr, v in attrs.items():
        if isinstance(v, dict):
            if set(v) != {"value", "type"} or not attr.isdigit():
                raise Unsupported(f"configure: write {attr}: {v!r}")
            key, dt, v = int(attr), v["type"], v["value"]
        else:
            if attr.isdigit():
                raise Unsupported(f"configure: write {attr} without a type")
            if options.get("manufacturerCode") is not None and attr not in cluster_table(cluster).get("custom", ()):
                raise Unsupported("configure: manufacturer specific write by name")
            key, dt = q(attr), cluster_attribute(cluster, attr)["type"]
        if dt not in DATA_TYPES or not isinstance(v, (int, float, bool)):
            raise Unsupported(f"configure: write {attr} type {dt} value {v!r}")
        lines.append(f"zcl::write({q(cluster)}, {key}, {q(DATA_TYPES[dt])}, {json.dumps(v)}{opts})")
    return lines


def opt(ep):
    return "" if ep is None else f", #{{ endpoint: {ep} }}"


def nested(head, lists):
    """`head` + step lists + `)`: on one line while each list has at most one step and the line
    stays short, else one step per line like hand-written scripts:

        zcl::attempt([
            zcl::report(..),
            zcl::read(..),
        ], [
            zcl::save_attributes(..),
        ])
    """
    one = head + ", ".join(f"[{', '.join(steps)}]" for steps in lists) + ")"
    if all(len(steps) <= 1 for steps in lists) and len(one) <= 100 and "\n" not in one:
        return one
    parts = ["[" + "".join(f"\n    {indent(x, 4)}," for x in steps) + "\n]" if steps else "[]" for steps in lists]
    return head + ", ".join(parts) + ")"
