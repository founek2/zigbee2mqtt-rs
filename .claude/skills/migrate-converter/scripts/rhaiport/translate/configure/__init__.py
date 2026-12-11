"""A definition's `configure` function -> `zcl::*` steps (`configure(src)`), and the same for the
function of m.poll (`function_steps`)."""

import re

from ...errors import Unsupported
from .parser import Configure
from .requests import MAGIC

# sinope.ts: the local time since 2000 written to the display (`zcl::write_local_time`)
LOCAL_TIME = re.compile(
    r"const thermostatDate = new Date\(\);\s*const thermostatTimeSec = thermostatDate\.getTime\(\) / 1000;\s*"
    r"const thermostatTimezoneOffsetSec = thermostatDate\.getTimezoneOffset\(\) \* 60;\s*"
    r"const (\w+) = Math\.round\(thermostatTimeSec - thermostatTimezoneOffsetSec - 946684800\);\s*"
    r"await (\w+)\.write\(\"(\w+)\", \{ \1 \}(?:, (\w+))?\);"
)


def configure(src: str | list[str] | None) -> Configure:
    c = Configure()
    if src is None:
        return c
    if isinstance(src, list):
        for f in src:
            if "configureMagicPacket" in f and "ignoreUnsupportedAttribute" in f:
                c.lines.append(MAGIC)
            else:
                raise Unsupported("configure array")
        return c
    m = re.match(r"(?:async )?\(device(?:, (\w+)(?:, \w+)?)?\) => \{", src)
    if not m:
        raise Unsupported("configure form")
    body = src[m.end() : src.rindex("}")]
    if m.group(1) and m.group(1) != "coordinatorEndpoint":
        # another name of the coordinator endpoint (`cordinatorEndpoint` in heiman.ts)
        body = re.sub(r"(?<![\w.$])%s(?![\w$])" % re.escape(m.group(1)), "coordinatorEndpoint", body)
    body = LOCAL_TIME.sub(
        lambda m: f'await {m.group(2)}.writeLocalTime("{m.group(3)}", "{m.group(1)}", {m.group(4) or "{}"});', body
    )
    c.stmts(body, {})
    return c


def function_steps(body: str) -> Configure:
    """The steps of a function body of other ZCL requests (m.poll's `poll`)."""
    c = Configure()
    c.stmts(body, {})
    return c
