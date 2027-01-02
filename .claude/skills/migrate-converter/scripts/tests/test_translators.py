"""The translators of single parts, on herdsman sources as the dump has them."""

import pytest
from conftest import needs_node

from rhaiport import sources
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


@needs_node
def test_configure_takes_request_options_from_a_constant_of_the_device_file():
    src = """async (device) => {
        const endpoint3 = device.getEndpoint(3);
        await endpoint3.read("hvacThermostat", [30464, 30465], manufacturerOptions);
    }"""
    # lytko.ts: `const manufacturerOptions = { manufacturerCode: Zcl.ManufacturerCode.CUSTOM_LYTKO }`
    with translating(definition(file="lytko.js")):
        assert configure(src).lines == [
            'zcl::read("hvacThermostat", [30464, 30465], #{ manufacturer_code: 0x7777, endpoint: 3 })'
        ]
    # wirenboard.ts: `{ manufacturerCode: sprutCode }`, a value it can't read
    with translating(definition(file="wirenboard.js")), pytest.raises(Unsupported, match="object literal"):
        configure(src)
    with translating(definition(file="tuya.js")), pytest.raises(Unsupported, match="options manufacturerOptions"):
        configure(src)


@needs_node
def test_the_reporting_table_is_herdsman_s():
    # crates/devices/src/reporting.rs, one line per helper of lib/reporting.js
    ours = {
        name: (cl, attr, mn, mx, ch, read)
        for name, (_, cl, attr, mn, mx, ch, read) in sources.reporting_helpers().items()
    }
    assert ours == sources.herdsman_reporting_helpers()


def test_configure_reporting_helpers():
    src = """async (device, coordinatorEndpoint) => {
        const endpoint = device.getEndpoint(1);
        await reporting.onOff(endpoint);
        await reporting.batteryVoltage(endpoint, { max: constants.repInterval.HOUR, change: null });
        try { await reporting.batteryPercentageRemaining(endpoint); } catch (e) { /* ignore */ }
        await reporting.readEletricalMeasurementMultiplierDivisors(endpoint, true);
        await reporting.readMeteringMultiplierDivisor(endpoint);
        await reporting.thermostatPIHeatingDemand(device.getEndpoint(2));
    }"""
    with translating(definition()):
        assert configure(src).lines == [
            "reporting::on_off(#{ endpoint: 1 })",
            "reporting::battery_voltage(#{ endpoint: 1, max: 3600, change: () })",
            # the read is skipped when the configure fails, as in herdsman
            "zcl::optional(reporting::battery_percentage_remaining(#{ endpoint: 1 }))",
            "reporting::read_electrical_measurement_multiplier_divisors(#{ endpoint: 1, frequency: true })",
            "reporting::read_metering_multiplier_divisor(#{ endpoint: 1 })",
            "reporting::thermostat_pi_heating_demand(#{ endpoint: 2 })",
        ]


@needs_node
def test_every_tuya_expose_the_definitions_use_is_native():
    import glob
    import re
    from pathlib import Path

    from rhaiport.paths import node_path
    from rhaiport.translate.tuya_exposes import cases

    files = glob.glob(str(node_path() / "zigbee-herdsman-converters/dist/devices/*.js"))
    used = {n for f in files for n in re.findall(r"tuya\.exposes\.(\w+)\(", Path(f).read_text())}
    assert used <= {name for name, _, _ in cases()}


@needs_node
def test_tuya_exposes_translate_to_their_calls():
    from rhaiport.translate.exposes import expose
    from rhaiport.translate.tuya_exposes import expose_list

    def text(name, access, description):
        label = name.replace("_", " ")
        return {
            "name": name,
            "label": label[:1].upper() + label[1:],
            "access": access,
            "type": "text",
            "property": name,
            "description": description,
        }

    power_l1 = {
        "name": "power_l1",
        "label": "Power l1",
        "access": 1,
        "type": "numeric",
        "property": "power_l1",
        "unit": "W",
        "description": "Instantaneous measured power (phase L1)",
    }
    switch_l2 = {
        "type": "switch",
        "endpoint": "l2",
        "features": [
            {
                "name": "state",
                "label": "State",
                "access": 3,
                "type": "binary",
                "property": "state_l2",
                "description": "On/off state of the switch",
                "value_on": "ON",
                "value_off": "OFF",
                "value_toggle": "TOGGLE",
                "endpoint": "l2",
            }
        ],
    }
    note = " Press the pair button to cancel."
    frost = {
        "name": "frost_protection",
        "label": "Frost protection",
        "access": 3,
        "type": "binary",
        "property": "frost_protection",
        "description": "When Anti-Freezing function is activated, the temperature in the house is kept at 8 °C." + note,
        "value_on": "ON",
        "value_off": "OFF",
    }
    days = [
        text(f"schedule_{d}", 3, f'Schedule for {d}, example: "HH:MM/C"')
        for d in ["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"]
    ]
    with translating(definition(file="tuya.js")):
        assert expose(power_l1) == 'tuya::exposes::power_with_phase("l1")'
        assert expose(switch_l2) == 'tuya::exposes::switch_().with_endpoint("l2")'
        assert expose(frost) == f'tuya::exposes::frost_protection("{note}")'
        assert expose_list([*days, power_l1], expose) == [
            'tuya::exposes::schedule_all_days(access::STATE_SET, "HH:MM/C")',
            'tuya::exposes::power_with_phase("l1")',
        ]
    # a device file that doesn't call tuya.exposes keeps the generic form
    with translating(definition(file="philips.js")):
        assert expose(power_l1).startswith('e::numeric("power_l1"')


def test_configure_reporting_is_one_frame_with_its_options():
    # datek.ts 0402946: several records and a manufacturer code in one configureReporting
    src = """async (device, coordinatorEndpoint) => {
        const endpoint = device.getEndpoint(1);
        const options = { manufacturerCode: zigbee_herdsman_1.Zcl.ManufacturerCode.DATEK_WIRELESS_AS };
        const payload = [
            { attribute: "lockState", minimumReportInterval: 0, maximumReportInterval: 3600, reportableChange: 1 },
            { attribute: "soundVolume", minimumReportInterval: 0, maximumReportInterval: 3600, reportableChange: 1 },
        ];
        await endpoint.configureReporting("closuresDoorLock", payload, options);
        await endpoint.configureReporting("genOnOff", [{ attribute: "onOff", minimumReportInterval: 0, maximumReportInterval: 60, reportableChange: 0 }], options);
        await endpoint.configureReporting("hvacThermostat", [{ attribute: { ID: 0x1000, type: 0x30 }, minimumReportInterval: 0, maximumReportInterval: 3600, reportableChange: null }]);
    }"""
    with translating(definition(file="datek.js")):
        assert configure(src).lines == [
            'zcl::report("closuresDoorLock", [\n'
            '    #{ attribute: "lockState", min: 0, max: 3600, change: 1 },\n'
            '    #{ attribute: "soundVolume", min: 0, max: 3600, change: 1 },\n'
            "], #{ manufacturer_code: 0x1337, endpoint: 1 })",
            'zcl::report("genOnOff", "onOff", 0, 60, 0, #{ manufacturer_code: 0x1337, endpoint: 1 })',
            # sunricher.ts SR-ZG9092A: `{ID, type}` keeps its type
            'zcl::report("hvacThermostat", #{ id: 0x1000, type: "enum8" }, 0, 3600, 0, #{ endpoint: 1 })',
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
