"""One statement of a configure (or poll) function, whitespace collapsed -> its steps.

`@statement(regex)` registers a translation; the first whose regex matches the whole statement
(and `when`, if given) wins, so the order below matters where regexes overlap (the reads)."""

import re
from collections.abc import Callable
from typing import TYPE_CHECKING

from ... import sources
from ...errors import Unsupported
from ...js import REP_INTERVAL, js_obj
from ...rhai import fields, q, rhai_map
from ..context import current
from .requests import (
    DATA_TYPES,
    MAGIC,
    cluster_attribute,
    cluster_table,
    configure_reporting,
    opt,
    request_options,
    write_attributes,
    zcl_options,
)

if TYPE_CHECKING:
    from .parser import Configure, Env

Handler = Callable[["Configure", re.Match, "Env", bool], None]
STATEMENTS: list[tuple[re.Pattern, Callable[[re.Match], bool] | None, Handler]] = []


def statement(pattern: str, when: Callable[[re.Match], bool] | None = None) -> Callable[[Handler], Handler]:
    def register(f: Handler) -> Handler:
        STATEMENTS.append((re.compile(pattern), when, f))
        return f

    return register


def endpoint_option(ep: int | None) -> list[str]:
    return [f"endpoint: {ep}"] if ep is not None else []


def options_map(o: list[str]) -> str:
    """`, #{ .. }` of request options, nothing without any."""
    return f", #{{ {', '.join(o)} }}" if o else ""


def attribute_list(src: str) -> str:
    """The attributes of a request: names and IDs (a variable is Unsupported, not Rhai)."""
    attrs = [a.strip() for a in src.split(",") if a.strip()]
    for a in attrs:
        if not re.fullmatch(r'"\w+"|0x[0-9a-fA-F]+|\d+', a):
            raise Unsupported(f"configure: variable {a} as an attribute")
    return ", ".join(attrs)


@statement(
    r'await (?:utils|\(0, utils_1)\.ignoreUnsupportedAttribute\)?\(async \(\) => (?:\{ (.+?); \}|(await [^;]+?)), "[^"]*"\)'
)
def _ignore_unsupported_attribute(c, m, env, optional):
    # only UNSUPPORTED_ATTRIBUTE is ignored in herdsman; here any failure
    c.statement(m.group(1) or m.group(2), env, True)


@statement(re.escape("await tuya.configureMagicPacket(device, coordinatorEndpoint)"))
def _magic_packet(c, m, env, optional):
    c.lines.append(MAGIC)


@statement(r"(?:device\.save\(\)|logger_1\.logger\..*)?")
def _nothing(c, m, env, optional):
    pass


@statement(r"await utils\.sleep\((\d+)\)")
def _sleep(c, m, env, optional):
    c.lines.append(f"zcl::wait({m.group(1)})")


@statement(r"const (\w+) = (\{[^{}]*\})")
def _const_options(c, m, env, optional):
    # request options used by later statements: `const options = { manufacturerCode: .. }`
    env["%" + m.group(1)] = request_options(m.group(2))


@statement(r"const (\w+) = device\.getEndpoint\((\w+)\)")
def _const_endpoint(c, m, env, optional):
    env[m.group(1)] = env.get(m.group(2), m.group(2))


@statement(r"const (\w+) = (device\.endpoints\b.*)")
def _const_found_endpoint(c, m, env, optional):
    env[m.group(1)] = c.ep(m.group(2), env)


@statement(r"(\w+)\s*(\.(?:read|write|command)\(.*\))\s*\.catch\(\(\w*\) => .*\)")
def _not_awaited(c, m, env, optional):
    # a request not awaited whose failure is only logged: `ep.read(..).catch((error) => ..)`
    c.statement(f"await {m.group(1)}{m.group(2)}", env, True)


@statement(r'const (\w+) = reporting\.payload\("(\w+)", ([\w.]+), ([\w.]+), ([\w.]+)\)')
def _reporting_payload(c, m, env, optional):
    # herdsman `reporting.payload(attribute, min, max, change)`: a one-entry reporting list
    def num(v: str) -> int:
        v = v.removeprefix("constants.repInterval.")
        return REP_INTERVAL[v] if v in REP_INTERVAL else int(v, 0)

    env["@" + m.group(1)] = [
        {
            "attribute": m.group(2),
            "minimumReportInterval": num(m.group(3)),
            "maximumReportInterval": num(m.group(4)),
            "reportableChange": num(m.group(5)),
        }
    ]


@statement(r"const (\w+) = (\[.*\])")
def _const_list(c, m, env, optional):
    # a list used by a later statement: `const binds = ["genBasic", ..]`, `const payload = [{..}]`
    env["@" + m.group(1)] = js_obj(m.group(2))


@statement(r"await reporting\.bind\((.+?), coordinatorEndpoint, (\[[^\]]*\]|\w+)\)")
def _bind(c, m, env, optional):
    ep = c.ep(m.group(1), env)
    for cluster in c.list_arg(m.group(2), env):
        if not isinstance(cluster, str):
            raise Unsupported(f"configure: bind {cluster!r}")
        c.add(f"zcl::bind({q(cluster)}{opt(ep)})", optional)


@statement(r"await (.+?)\.unbind\(\"(\w+)\", coordinatorEndpoint\)")
def _unbind(c, m, env, optional):
    # herdsman skips it without a recorded binding to the coordinator, as does the action
    ep = c.ep(m.group(1), env)
    c.add(f"zcl::unbind_if_bound({q(m.group(2))}{opt(ep)})", optional)


@statement(r"await (.+?)\.configureReporting\(\"(\w+)\", (\[.*\]|\w+)(?:, (\w+|\{[^{}]*\}))?\)")
def _configure_reporting(c, m, env, optional):
    report_options = dict(c.options(m.group(4), env)) if m.group(4) else {}
    # the custom cluster's own code, which the reporting request carries anyway
    if report_options.get("manufacturerCode") == (cluster_table(m.group(2)) or {}).get("manufacturerCode"):
        report_options.pop("manufacturerCode", None)
    ep = c.ep(m.group(1), env)
    c.add(configure_reporting(m.group(2), c.list_arg(m.group(3), env), report_options, ep), optional)


@statement(r"await (.+?)\.write\(\"(\w+)\", (\{.*?\})(?:, (\{[^{}]*\}|\w+))?\)")
def _write(c, m, env, optional):
    ep = c.ep(m.group(1), env)
    for line in write_attributes(m.group(2), js_obj(m.group(3)), c.options(m.group(4), env), ep):
        c.add(line, optional)


@statement(
    r"await reporting\.(\w+)\((.+?)(?:, (\{[^}]*\}|\w+))?\)", when=lambda m: m.group(1) in sources.reporting_helpers()
)
def _reporting_helper(c, m, env, optional):
    rhai = sources.reporting_helpers()[m.group(1)][0]
    # the overrides: a literal or a `const overrides = { min, max, change }` named before;
    # reporting.ts reads nothing else of them
    o = c.options(m.group(3), env)
    ep = c.ep(m.group(2), env)
    keys = ([] if ep is None else [f"endpoint: {ep}"]) + [
        f"{k}: {rhai_value(o[k])}" for k in ("min", "max", "change") if k in o
    ]
    c.add(f"reporting::{rhai}({fields(keys) if keys else ''})", optional)


@statement(r"await reporting\.readEletricalMeasurementMultiplierDivisors\((\w[\w.()0-9]*?)(, true)?\)")
def _read_electrical_divisors(c, m, env, optional):
    ep = c.ep(m.group(1), env)
    keys = ([] if ep is None else [f"endpoint: {ep}"]) + (["frequency: true"] if m.group(2) else [])
    c.add(f"reporting::read_electrical_measurement_multiplier_divisors({fields(keys) if keys else ''})", optional)


@statement(r"await reporting\.readMeteringMultiplierDivisor\((.+?)\)")
def _read_metering_divisor(c, m, env, optional):
    ep = c.ep(m.group(1), env)
    args = "" if ep is None else fields([f"endpoint: {ep}"])
    c.add(f"reporting::read_metering_multiplier_divisor({args})", optional)


def rhai_value(v):
    """An override's value: `null` is `()`."""
    if v is None:
        return "()"
    if isinstance(v, bool):
        return str(v).lower()
    if isinstance(v, (int, float)):
        return repr(v)
    raise Unsupported(f"configure: reporting override {v!r}")


@statement(r"(?:await )?(.+?)\.saveClusterAttributeKeyValue\(\"(\w+)\", (\{.*\})\)")
def _save_attributes(c, m, env, optional):
    ep = c.ep(m.group(1), env)
    o = js_obj(m.group(3))
    values = ", ".join(f"{k}: {v}" for k, v in o.items())
    c.lines.append(f"zcl::save_attributes({q(m.group(2))}, #{{ {values} }}, #{{ endpoint: {ep} }})")


@statement(r"await (.+?)\.read\(\"(\w+)\", \[([^\]]*)\]\)")
def _read(c, m, env, optional):
    ep = c.ep(m.group(1), env)
    c.add(f"zcl::read({q(m.group(2))}, [{attribute_list(m.group(3))}]{opt(ep)})", optional)


# a cluster given by its ID (`endpoint.read(0xe001, [0xd011])`, a custom cluster of tuyaBase)
@statement(r"await (.+?)\.read\((0x[0-9a-fA-F]+|\d+), \[([^\]]*)\]\)")
def _read_cluster_id(c, m, env, optional):
    # an ID no cluster has stays a number, as herdsman's `getCluster` names it
    name = current().cluster_named(int(m.group(2), 0)) or str(int(m.group(2), 0))
    ep = c.ep(m.group(1), env)
    c.add(f"zcl::read({q(name)}, [{attribute_list(m.group(3))}]{opt(ep)})", optional)


# devices/lumi.ts: `{ manufacturerCode: manufacturerCode }` (lumi.manufacturerCode)
@statement(
    r"await (.+?)\.read\(\"(\w+)\", \[([^\]]*)\], \{ manufacturerCode: manufacturerCode \}\)",
    when=lambda m: current().file == "lumi.js",
)
def _read_lumi(c, m, env, optional):
    ep = c.ep(m.group(1), env)
    attrs = ", ".join(a.strip() for a in m.group(3).split(","))
    o = ["manufacturer_code: lumi::MANUFACTURER_CODE", *endpoint_option(ep)]
    c.add(f"zcl::read({q(m.group(2))}, [{attrs}]{options_map(o)})", optional)


# a read with a named manufacturer code (heiman.ts: HEIMAN_TECHNOLOGY_CO_LTD)
@statement(
    r"await (.+?)\.read\(\"(\w+)\", \[([^\]]*)\], \{ manufacturerCode: zigbee_herdsman_1\.Zcl\.ManufacturerCode\.(\w+),? \}\)"
)
def _read_named_manufacturer(c, m, env, optional):
    ep = c.ep(m.group(1), env)
    o = [f"manufacturer_code: {sources.manufacturer_code(m.group(4))}", *endpoint_option(ep)]
    c.add(f"zcl::read({q(m.group(2))}, [{attribute_list(m.group(3))}]{options_map(o)})", optional)


# a read with other request options (`const options = {..}`, `{ sendPolicy: "immediate" }`)
@statement(r"await (.+?)\.read\(\"(\w+)\", \[([^\]]*)\], (\w+|\{[^{}]*\})\)")
def _read_with_options(c, m, env, optional):
    ep = c.ep(m.group(1), env)
    o = zcl_options(c.options(m.group(4), env), "read") + endpoint_option(ep)
    c.add(f"zcl::read({q(m.group(2))}, [{attribute_list(m.group(3))}]{options_map(o)})", optional)


@statement(r"await (.+?)\.command\(\"(\w+)\", \"(\w+)\", (\{.*?\})(?:, (\w+|\{[^{}]*\}))?\)")
def _command(c, m, env, optional):
    if m.group(2) not in sources.clusters():
        raise Unsupported(f"configure: cluster {m.group(2)} not in herdsman's table")
    ep = c.ep(m.group(1), env)
    o = zcl_options(c.options(m.group(5), env), "command") + endpoint_option(ep)
    c.add(f"zcl::command({q(m.group(2))}, {q(m.group(3))}, {rhai_map(js_obj(m.group(4)))}{options_map(o)})", optional)


@statement(r"await (.+?)\.writeLocalTime\(\"(\w+)\", \"(\w+)\", (\w+|\{[^{}]*\})\)")
def _write_local_time(c, m, env, optional):
    ep = c.ep(m.group(1), env)
    dt = DATA_TYPES[cluster_attribute(m.group(2), m.group(3))["type"]]
    o = zcl_options(c.options(m.group(4), env), "write") + endpoint_option(ep)
    c.add(f"zcl::write_local_time({q(m.group(2))}, {q(m.group(3))}, {q(dt)}, #{{ {', '.join(o)} }})", optional)


@statement(r'device\.powerSource = "([^"]+)"')
def _power_source(c, m, env, optional):
    c.lines.append(f"zcl::set_power_source({q(m.group(1))})")


@statement(r'device\.type = "(\w+)"')
def _device_type(c, m, env, optional):
    c.device_type = m.group(1)


@statement(r'utils\.attachOutputCluster\(device, (.+?), "(\w+)"\)')
def _attach_output_cluster(c, m, env, optional):
    c.lines.append(f"zcl::attach_output_cluster({q(m.group(2))}, #{{ endpoint: {c.ep(m.group(1), env)} }})")
