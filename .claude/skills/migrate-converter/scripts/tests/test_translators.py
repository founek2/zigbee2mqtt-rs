"""The translators of single parts, on herdsman sources as the dump has them."""

import pytest

from rhaiport.errors import Unsupported
from rhaiport.translate.conditions import device_condition, entity_condition, predicate
from rhaiport.translate.configure import configure
from rhaiport.translate.context import translating
from rhaiport.translate.datapoints import tuya_datapoints, value_converter
from rhaiport.translate.extends import extend
from rhaiport.translate.extends.registry import HANDLERS
from rhaiport.translate.script import DeviceType, Poll


def definition(**fields):
    base = {"model": "M", "vendor": "V", "description": "D", "file": "tuya.js", "extend": [], "meta": None}
    return {**base, **fields}


def test_predicates():
    assert (
        predicate('(m) => ["_TZ3000_a", "_TZ3000_b"].includes(m)') == '#{ if_manufacturer: ["_TZ3000_a", "_TZ3000_b"] }'
    )
    assert predicate('(m) => m !== "a" && m !== "b"') == '#{ unless_manufacturer: ["a", "b"] }'
    with pytest.raises(Unsupported, match="predicate"):
        predicate("(m) => m.startsWith('x')")


def test_device_conditions():
    assert device_condition('(device) => device.manufacturerName === "a"') == '#{ manufacturer_name: ["a"] }'
    assert (
        device_condition('(device) => ["a", "b"].includes(device.manufacturerName) && device.applicationVersion === 64')
        == '#{ manufacturer_name: ["a", "b"], app_version: [64], all: true }'
    )
    assert (
        device_condition('(device) => device.manufacturerName !== "a" && device.manufacturerName !== "b"')
        == '#{ manufacturer_name: ["a", "b"], not: true }'
    )
    assert entity_condition("(entity) => !!entity.getDevice().getEndpoint(12)") == "#{ endpoint: [12] }"


def test_value_converters():
    assert value_converter({"vc": "raw"}) == '"raw"'
    assert value_converter({"vc_call": "basic.lookup", "args": [{"default": 0, "on": {"tuya_enum": 1}}]}) == (
        '#{ lookup: #{ "default": 0, "on": tuya::enum_(1) } }'
    )
    assert value_converter({"vc_call": "basic.divideBy", "args": [10]}) == "#{ divide_by: 10 }"
    with pytest.raises(Unsupported, match="value converter nope"):
        value_converter({"vc": "nope"})
    assert tuya_datapoints([[1, "state", {"vc": "onOff"}, {"optimistic": False}]]) == (
        'tuya::datapoints([\n            [1, "state", "onOff", #{ optimistic: false }],\n        ])'
    )


def test_configure_statements():
    src = """async (device, coordinatorEndpoint) => {
        const endpoint = device.getEndpoint(1);
        await reporting.bind(endpoint, coordinatorEndpoint, ["genOnOff", "genBasic"]);
        await endpoint.read("genBasic", ["zclVersion"]);
        await utils.sleep(500);
        await endpoint.write("genOnOff", { 0x8001: { value: 1, type: 0x30 } });
        device.powerSource = "Mains (single phase)";
        device.save();
    }"""
    with translating(definition()):
        c = configure(src)
    assert c.lines == [
        'zcl::bind("genOnOff", #{ endpoint: 1 })',
        'zcl::bind("genBasic", #{ endpoint: 1 })',
        'zcl::read("genBasic", ["zclVersion"], #{ endpoint: 1 })',
        "zcl::wait(500)",
        'zcl::write("genOnOff", 32769, "enum8", 1, #{ endpoint: 1 })',
        'zcl::set_power_source("Mains (single phase)")',
    ]


def test_configure_try_catch_and_device_branches():
    src = """async (device, coordinatorEndpoint) => {
        const endpoint = device.getEndpoint(1);
        try { await endpoint.read("genBasic", ["zclVersion"]); } catch (e) { /* ignore */ }
        if (device.manufacturerName === "a") { await endpoint.read("genOnOff", ["onOff"]); }
    }"""
    with translating(definition()):
        c = configure(src)
    assert c.lines == [
        'zcl::optional(zcl::read("genBasic", ["zclVersion"], #{ endpoint: 1 }))',
        # over 100 characters: one step per line
        'zcl::if_device(#{ manufacturer_name: ["a"] }, [\n    zcl::read("genOnOff", ["onOff"], #{ endpoint: 1 }),\n], [])',
    ]


def test_configure_names_what_it_cannot_translate():
    with translating(definition()), pytest.raises(Unsupported, match=r"configure: await device\.interview"):
        configure("async (device) => { await device.interview(); }")


def test_extends_by_table_and_handler():
    with translating(definition()):
        assert extend({"name": "m.temperature", "args": []}) == ["temperature()"]
        assert extend({"name": "m.identify", "args": [{"isSleepy": True}]}) == ["identify(#{ is_sleepy: true })"]
        assert extend({"name": "m.forceDeviceType", "args": [{"type": "Router"}]}) == [DeviceType("Router")]
        assert extend({"name": "m.writeTimeDaily", "args": [{"endpointId": 1}]}) == [
            Poll("#{ interval: 86400, actions: [zcl::write_local_time(1)] }")
        ]
        # a form the handler doesn't know: the blocker names the extend
        with pytest.raises(Unsupported, match=r"^extend m\.forceDeviceType$"):
            extend({"name": "m.forceDeviceType", "args": [{"type": "Router", "x": 1}]})
        # an unknown vendor wrapper falls back to the m.* call it returned
        inner = {"name": "m.temperature", "args": []}
        assert extend({"name": "acme.temperature", "args": [], "inner": inner}) == ["temperature()"]


def test_handlers_are_registered():
    assert {"m.onOff", "m.light", "tuya.tuyaBase", "m.thermostat", "yale.lockExtend", "m.poll"} <= set(HANDLERS)
