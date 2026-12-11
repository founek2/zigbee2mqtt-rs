"""m.thermostat -> `thermostat(#{..})` (snake case part keys, setpoint names kept)."""

import json
from collections.abc import Callable
from typing import Any

from ...errors import Unsupported
from ...rhai import q, rhai_map
from .registry import extend
from .values import access_value, reporting_value

THERMOSTAT_PARTS = {
    "localTemperature": "local_temperature",
    "localTemperatureCalibration": "local_temperature_calibration",
    "setpoints": "setpoints",
    "systemMode": "system_mode",
    "runningState": "running_state",
    "runningMode": "running_mode",
    "piHeatingDemand": "pi_heating_demand",
    "ctrlSeqeOfOper": "ctrl_seqe_of_oper",
}


def m_thermostat(args):
    """`m.thermostat({...})` → `thermostat(#{..})` (snake case part keys, setpoint names kept)."""
    if len(args) != 1 or not isinstance(args[0], dict):
        raise Unsupported("m.thermostat arguments")

    def skip(v):
        if v != {"skip": True}:
            raise Unsupported(f"m.thermostat skip {v}")
        return "#{ skip: true }"

    def configure(v):
        parts = []
        for k, x in v.items():
            if k == "skip" and x is True:
                parts.append("skip: true")
            elif k == "reporting":
                if isinstance(x, dict) and any(c is None for c in x.values()):
                    raise Unsupported(f"m.thermostat reporting {x}")
                parts.append(f"reporting: {rhai_map(x) if isinstance(x, dict) else reporting_value(x)}")
            elif k == "access":
                parts.append(f"access: {access_value(x)}")
            else:
                raise Unsupported(f"m.thermostat configure {k}")
        return "#{ " + ", ".join(parts) + " }"

    def part(name, v):
        if not isinstance(v, dict):
            raise Unsupported(f"m.thermostat {name} {v!r}")
        keys: dict[str, tuple[str, Callable[[Any], str]]] = {
            "values": ("values", rhai_map),
            "configure": ("configure", configure),
            "toZigbee": ("to_zigbee", skip),
            "fromZigbee": ("from_zigbee", skip),
        }
        if name == "piHeatingDemand":
            keys["dontMapPIHeatingDemand"] = ("dont_map_pi_heating_demand", json.dumps)
        out = []
        for k, x in v.items():
            if k not in keys:
                raise Unsupported(f"m.thermostat {name}.{k}")
            key, conv = keys[k]
            out.append(f"{key}: {conv(x)}")
        return "#{ " + ", ".join(out) + " }"

    out = []
    for k, v in args[0].items():
        if k == "endpoint" and isinstance(v, str):
            out.append(f"endpoint: {q(v)}")
            continue
        if k not in THERMOSTAT_PARTS:
            raise Unsupported(f"m.thermostat {k}")
        out.append(f"{THERMOSTAT_PARTS[k]}: {part(k, v)}")
    return "thermostat(#{ " + ", ".join(out) + " })"


@extend("m.thermostat")
def _thermostat(args):
    return [m_thermostat(args)]
