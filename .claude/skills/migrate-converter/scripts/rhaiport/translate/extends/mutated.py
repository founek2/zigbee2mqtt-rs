"""MUTATED extends: an m.* result a vendor wrapper changed after the call (dump.js records the
`diff`), recognised by the device file and what changed."""

import json

from ...errors import Unsupported
from ..context import current
from ..script import Fragment
from .generic import m_on_off
from .light import wrapped_light
from .thermostat import m_thermostat

# lib/philips.ts philips2Cluster (addManuSpecificPhilips2Cluster)
PHILIPS2_CLUSTER = (
    'custom_cluster("manuSpecificPhilips2", 64515, #{ "state": #{ id: 2, type: 65 } }, #{ manufacturer_code: 4107 })'
)


def mutated(e) -> list[Fragment]:
    name, file = e["name"], current().file
    diff = e.get("diff", {})
    if name == "MUTATED m.light":
        return [wrapped_light(e)]
    if (
        name == "MUTATED m.onOff"
        and file == "philips.js"
        and set(diff) == {"configure_changed", "onEvent_changed", "ota"}
    ):
        # philips.m.onOff: m.onOff({ota: true, ...args}) with addManuSpecificPhilips2Cluster
        return [m_on_off(e.get("args") or []), PHILIPS2_CLUSTER]
    if (
        name == "MUTATED m.windowCovering"
        and file == "somfy.js"
        and e.get("args") == [{"controls": ["lift"]}]
        and "getGlydeaState" in json.dumps(diff)
    ):
        # glydeaWindowCovering: its converters drop the motor's spurious position 0 (native)
        return ["somfy::glydea_window_covering()"]
    if (
        name == "MUTATED m.thermostat"
        and file == "elko.js"
        and set(diff) == {"fromZigbee_added", "toZigbee_added", "exposes_changed"}
        and "elkoPowerStatus" in json.dumps(diff)
    ):
        # elkoExtend.elkoThermostat: ELKO's climate features, power and converters (base module)
        return [m_thermostat(e["args"]).replace("thermostat(", "local::elko_thermostat(", 1)]
    if name == "MUTATED m.onOff" and file == "gledopto.js" and set(diff) == {"onEvent_changed"}:
        # gledoptoOnOff: its onEvent is a 5 s poll of genOnOff onOff
        return ["local::" + m_on_off(e.get("args") or []).replace("on_off(", "on_off_with_poll(", 1)]
    raise Unsupported(f"extend {name}")
