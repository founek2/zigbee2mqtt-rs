"""What the translators read from elsewhere, loaded on first use: the native building blocks in
the Rust sources, and herdsman's tables and JavaScript (NODE_PATH)."""

import json
import re
import subprocess
from functools import cache
from pathlib import Path

from .errors import Unsupported
from .js import REP_INTERVAL
from .paths import JS, ROOT, node_path


def node(script: str, *args: str) -> str:
    """The output of a script of js/ (with NODE_PATH); a failure raises CalledProcessError."""
    return subprocess.check_output(["node", str(JS / script), *args], text=True)


def herdsman(path: str) -> str:
    """A file of zigbee-herdsman-converters' dist."""
    return (node_path() / "zigbee-herdsman-converters" / "dist" / path).read_text()


@cache
def file_constant(file: str, name: str) -> str | None:
    """The object literal of a device file's top-level `const <name> = {..};` (dist/devices/<file>)."""
    m = re.search(r"^const %s = (\{.*?\});$" % re.escape(name), herdsman(f"devices/{file}"), re.S | re.M)
    return m.group(1) if m else None


@cache
def value_converters() -> frozenset[str]:
    """The names `ValueConverter::named` (crates/devices/src/vendors/tuya/value_converters.rs) and the
    lookups of value_lookups.rs know."""
    src = (ROOT / "crates/devices/src/vendors/tuya/value_converters.rs").read_text()
    body = src[src.index("pub fn named(name: &str)") :]
    body = body[: body.index("\n    }\n")]
    arms = "".join(re.findall(r'^\s+((?:"[A-Za-z0-9_]+"\s*\|?\s*)+)=>', body, re.M))
    lookups = (ROOT / "crates/devices/src/vendors/tuya/value_lookups.rs").read_text()
    return frozenset(re.findall(r'"([A-Za-z0-9_]+)"', arms)) | frozenset(
        re.findall(r'^\s+"([A-Za-z0-9_]+)" =>', lookups, re.M)
    )


@cache
def clusters() -> dict:
    """herdsman's cluster table as our ZCL has it (crates/protocol/src/zcl/herdsman_clusters.json)."""
    path = ROOT / "crates/protocol/src/zcl/herdsman_clusters.json"
    return json.loads(path.read_text())["clusters"]


@cache
def reporting_helpers() -> dict[str, tuple]:
    """The `reporting::` helpers of crates/devices/src/reporting.rs (herdsman's lib/reporting.js):
    herdsman name -> (Rhai name, cluster, attr, min, max, change, read). A `null` change is
    `"()"`; `read` is whether the helper reads the attribute after configuring it."""
    src = (ROOT / "crates/devices/src/reporting.rs").read_text()
    consts = dict(re.findall(r"^const (\w+): u16 = (\d+);", src, re.M))
    pat = r'helper\("(\w+)", "(\w+)", "(\w+)", "(\w+)", (\w+), (\w+), (Some\(\d+\)|None), (READ|NO_READ)\)'

    def interval(v: str) -> int:
        return int(consts.get(v, v))

    out = {}
    for name, rhai, cluster, attr, mn, mx, ch, read in re.findall(pat, src):
        change = "()" if ch == "None" else int(ch[5:-1])
        out[name] = (rhai, cluster, attr, interval(mn), interval(mx), change, read == "READ")
    if not out:
        raise SystemExit("rhaiport: no reporting helpers in crates/devices/src/reporting.rs (format changed?)")
    return out


def herdsman_reporting_helpers() -> dict[str, tuple]:
    """herdsman's lib/reporting.js helpers `payload(attr, min, max, change)` + configureReporting
    (+ a read): name -> (cluster, attr, min, max, change, read), compared with
    [`reporting_helpers`] by the tests."""
    src = herdsman("lib/reporting.js")
    pat = (
        r'const (\w+) = async \(endpoint, overrides\) => \{\s*const p = payload\("(\w+)", ([^,]+), ([^,]+), ([^,]+), '
        r'overrides\);\s*await endpoint\.configureReporting\("(\w+)", p\);\s*'
        r'(?:await endpoint\.read\("\w+", \["(\w+)"\]\);\s*)?\};'
    )

    def value(v: str):
        return REP_INTERVAL[v.split(".")[-1]] if "repInterval" in v else ("()" if v == "null" else int(v))

    out = {}
    for m in re.finditer(pat, src):
        name, attr, mn, mx, ch, cluster, read = m.groups()
        out[name] = (cluster, attr, value(mn), value(mx), value(ch), read is not None)
    return out


@cache
def fz_convert_source(name: str) -> str:
    """The `convert` source of herdsman's `fz.<name>` (dist/converters/fromZigbee.js)."""
    src = herdsman("converters/fromZigbee.js")
    m = re.search(r"^exports\." + name + r" = \{\n(.*?)^\};", src, re.S | re.M)
    if not m or "convert: " not in m.group(1):
        raise SystemExit(f"rhaiport: fz.{name} not found in fromZigbee.js")
    body = m.group(1)[m.group(1).index("convert: ") + len("convert: ") :]
    return body[: body.rindex("}") + 1]


@cache
def _manufacturer_codes() -> str:
    path = Path("zigbee-herdsman/dist/zspec/zcl/definition/manufacturerCode.js")
    return (node_path() / path).read_text()


def manufacturer_code(name: str) -> str:
    """zigbee-herdsman's `Zcl.ManufacturerCode.<name>` as its number."""
    m = re.search(r'ManufacturerCode\["%s"\] = (\d+)' % re.escape(name), _manufacturer_codes())
    if not m:
        raise Unsupported(f"manufacturer code {name}")
    return m.group(1)


@cache
def expose_presets() -> dict[str, dict]:
    """{rhai preset name: herdsman expose JSON} for the argument-less presets."""
    rs = (ROOT / "crates/devices/src/script/modules/expose.rs").read_text()
    names = [n + "_" if n == "switch" else n for n in re.findall(r'"(\w+)" => presets::', rs)]
    return json.loads(node("presets.js", *names))
