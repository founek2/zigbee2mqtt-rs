"""Vendor extends (lib/<vendor>.ts) -> their native or base-module equivalents."""

import json
from typing import Any

from ...errors import Unsupported
from ...rhai import q
from .generic import generic_extend
from .registry import NoMatch, extend


def yale_lock_extend(args):
    """yale.ts `lockExtend(meta, lockStateOptions, binds)` -> `local::lock_extend(..)`
    (crates/devices/definitions/yale/base/local.rhai)."""
    if len(args) > 3:
        raise Unsupported("yale.lockExtend arguments")
    out = []
    if args:
        meta = args[0] or {}
        battery = meta.get("battery", {})
        if set(meta) - {"battery", "pinCodeCount"} or set(battery) - {"dontDividePercentage"}:
            raise Unsupported(f"yale.lockExtend meta {meta}")
        parts = []
        if "dontDividePercentage" in battery:
            parts.append(f"battery: #{{ dont_divide_percentage: {json.dumps(battery['dontDividePercentage'])} }}")
        if "pinCodeCount" in meta:
            parts.append(f"pin_code_count: {meta['pinCodeCount']}")
        out.append("#{ " + ", ".join(parts) + " }" if parts else "#{}")
    if len(args) > 1:
        options = args[1]
        if options is False or options is None:
            out.append("false" if options is False else "()")
        elif isinstance(options, dict) and set(options) <= {"max"}:
            out.append(f"#{{ max: {options['max']} }}" if options else "#{}")
        else:
            raise Unsupported(f"yale.lockExtend lockStateOptions {options}")
    if len(args) > 2:
        out.append("[" + ", ".join(q(c) for c in args[2]) + "]")
    return f"local::lock_extend({', '.join(out)})"


def _nodon_pilot_wire(args):
    if len(args) != 1 or not isinstance(args[0], bool):
        raise Unsupported(f"nodon.nodonPilotWire arguments {args}")
    return f"nodon::pilot_wire({json.dumps(args[0])})"


# one extend of those a vendor call returns, (name, part) -> its translation of the call's arguments
# (part 0 of nodonPilotWire, its custom cluster, is dumped as the m.deviceAddCustomCluster it is)
PART_EXTENDS = {
    ("nodon.nodonPilotWire", 1): _nodon_pilot_wire,
}


# vendor extends without arguments -> their native / inline equivalent
VENDOR_EXTENDS = {
    "ledvance.ledvancePowerOnBehavior": "ledvance_power_on_behavior()",
    "sunricher.externalSwitchType": "sunricher::external_switch_type()",
    "sunricher.minimumPWM": "sunricher::minimum_pwm()",
    "sunricher.motorControl": "sunricher::motor_control()",
    "lumi.lumiZigbeeOTA": "lumi::zigbee_ota()",
    "lumi.lumiIndicatorLight": "lumi::indicator_light()",
    # sonoff.ts SS-Z2N: a new measurement on request
    "sonoff.sonoffExtend.ssZ2nRefreshMeasurements": (
        'extend(#{ exposes: [e::enum_("refresh_measurements", access::SET, ["refresh"]).with_description('
        '"Click Refresh to take new soil temperature and moisture measurements. The device will report the latest '
        'readings once the measurements are complete.")], to_zigbee: [#{ key: ["refresh_measurements"], '
        'convert_set: |key, value, meta| #{ actions: [zcl::command("customClusterEwelink", "refreshMeasurements", #{})], '
        "state: #{ refresh_measurements: value } } }] })"
    ),
    "ikea.ikeaBattery": "ikea::battery()",
    "ikea.ikeaConfigureGenPollCtrl": "ikea::configure_gen_poll_ctrl()",
    "ikea.ikeaConfigureRemote": "ikea::configure_remote()",
    "ikea.ikeaConfigureStyrbar": "ikea::configure_styrbar()",
    "ikea.handleAppVersionReadRequest": "ikea::handle_app_version_read_request()",
    "ikea.smartPlugLedEnable": "ikea::smart_plug_led_enable()",
    # crates/devices/definitions/pushok_hardware/base/local.rhai
    "pushok.pushokExtend.pulseCounter": "local::pulse_counter()",
    "pushok.pushokExtend.extendedTemperature": "local::extended_temperature()",
    # crates/devices/definitions/ikea/base/local.rhai
    "ikea.addIkeaGenScenesCluster": "local::gen_scenes_cluster()",
    "ikea.styrbarCommandOn": "local::styrbar_command_on()",
    "ikea.tradfriCommandsOnOff": "local::tradfri_commands_on_off()",
    "ikea.tradfriCommandsLevelCtrl": "local::tradfri_commands_level_ctrl()",
    "ikea.ikeaBilresaDouble": "local::bilresa_double()",
    "lumi.lumiPreventLeave": "lumi::prevent_leave()",
    "lumi.fp1eSpatialLearning": "lumi::fp1e_spatial_learning()",
    "lumi.fp1eRestartDevice": "lumi::fp1e_restart_device()",
    "lumi.addManuSpecificLumiCluster": "lumi::manu_specific_cluster()",
    "legrand.addLegrandDevicesCluster": "legrand::devices_cluster()",
    "legrand.addLegrandDevices2Cluster": "legrand::devices2_cluster()",
    "legrand.addLegrandDevices3Cluster": "legrand::devices3_cluster()",
    "legrand.addLegrandClosuresWindowCovering": "legrand::closures_window_covering_cluster()",
    "legrand.addLegrandHaElectricalMeasurement": "legrand::ha_electrical_measurement_cluster()",
    "zosung.addZosungIRTransmitCluster": "zosung::ir_transmit_cluster()",
    "zosung.addZosungIRControlCluster": "zosung::ir_control_cluster()",
    "develco.addCustomClusterManuSpecificDevelcoGenBasic": "develco::gen_basic_cluster()",
    "develco.addCustomClusterManuSpecificDevelcoIasZone": "develco::ias_zone_cluster()",
    "develco.addCustomClusterManuSpecificDevelcoAirQuality": "develco::air_quality_cluster()",
    "develco.addCustomDevelcoSeMeteringCluster": "develco::se_metering_cluster()",
    "develco.readGenBasicPrimaryVersions": "develco::read_gen_basic_primary_versions()",
    "develco.faultStatus": "develco::fault_status()",
    "develco.batteryLowAA": "develco::battery_low_aa()",
    "develco.airQuality": "develco::air_quality()",
    # heiman.ts heimanExtend members (crates/devices/definitions/heiman/base/local.rhai)
    "heiman.addCustomClusterHeimanSpecificScenes": "local::specific_scenes_cluster()",
    "heiman.heimanExtend.heimanClusterRadar": "local::radar_cluster()",
    "heiman.heimanExtend.heimanClusterRadarActiveIndicatorExtend": "local::radar_active_indicator()",
    "heiman.heimanExtend.heimanClusterRadarSubRegionEnableExtend": "local::radar_sub_region_enable()",
    "heiman.heimanExtend.heimanClusterRadarSensitivityExtend": "local::radar_sensitivity()",
    "heiman.heimanExtend.heimanClusterRadarCellMountedTableExtend": "local::radar_cell_mounted_table()",
    "heiman.heimanExtend.heimanClusterRadarWallMountedTableExtend": "local::radar_wall_mounted_table()",
    "heiman.heimanExtend.heimanClusterRadarSubRegionIsolationTableExtend": "local::radar_sub_region_isolation_table()",
    "heiman.heimanExtend.heimanClusterRadarSenseExtend": "local::radar_sense()",
    "heiman.heimanExtend.heimanClusterLegacyIlluminanceExtend": "local::legacy_illuminance()",
    "heiman.heimanExtend.heimanClusterDeviceFaultState": "local::device_fault_state()",
    "heiman.heimanExtend.heimanClusterSensorFaultState": "local::sensor_fault_state()",
    "heiman.heimanExtend.heimanClusterDeviceMuteState": "local::device_mute_state()",
    "heiman.heimanExtend.iasZoneInitiateTestMode": "local::ias_zone_initiate_test_mode()",
    "heiman.heimanExtend.heimanClusterSensorMutable": "local::sensor_mutable()",
    "heiman.heimanExtend.heimanClusterSensorInterconnectable": "local::sensor_interconnectable()",
    "heiman.heimanExtend.heimanClusterSensorActiveTrigger": "local::sensor_active_trigger()",
    "heiman.heimanExtend.heimanClusterSensorTestTrigger": "local::sensor_test_trigger()",
    # lib/adurosmart.ts onOffReporting(): configure only
    "adurosmart.onOffReporting": 'extend(#{ configure: [zcl::bind("genOnOff", #{ endpoint: 1 }), '
    'zcl::report("genOnOff", "onOff", 0, 300, 1, #{ endpoint: 1 })] })',
}

DEVELCO_PRESETS: dict[str, tuple[str, dict[str, Any]]] = {
    "develco.temperature": ("m.temperature", {}),
    "develco.deviceTemperature": (
        "m.deviceTemperature",
        {"reporting": {"min": "5_MINUTES", "max": "1_HOUR", "change": 2}},
    ),
    "develco.currentSummation": (
        "m.numeric",
        {
            "name": "current_summation",
            "cluster": "seMetering",
            "attribute": "develcoCurrentSummation",
            "description": "Current summation value sent to the display. e.g. 570 = 0,570 kWh",
            "access": "SET",
            "valueMin": 0,
            "valueMax": 268435455,
        },
    ),
    "develco.pulseConfiguration": (
        "m.numeric",
        {
            "name": "pulse_configuration",
            "cluster": "seMetering",
            "attribute": "develcoPulseConfiguration",
            "description": "Pulses per kwh. Default 1000 imp/kWh. Range 0 to 65535",
            "access": "ALL",
            "valueMin": 0,
            "valueMax": 65535,
        },
    ),
}


@extend("yale.lockExtend")
def _yale_lock(args):
    return [yale_lock_extend(args)]


@extend("heiman.heimanExtend.heimanClusterIndicatorLight")
def _heiman_indicator_light(args):
    if len(args) > 1 or (args and not isinstance(args[0], str)):
        raise NoMatch
    return [f"local::indicator_light({q(args[0])})" if args else "local::indicator_light()"]


@extend("lumi.lumiReadPositionOnReport")
def _lumi_read_position_on_report(args):
    if args not in (["genAnalogOutput"], ["genMultistateOutput"], ["genBasic"]):
        raise NoMatch
    return [f"lumi::read_position_on_report({q(args[0])})"]


@extend("develco.customPulseTrigger")
def _develco_custom_pulse_trigger(args):
    if len(args) > 1 or not set(args[0] if args else {}) <= {"endpointNames"}:
        raise NoMatch
    names = (args[0] if args else {}).get("endpointNames")
    return [
        f"develco::custom_pulse_trigger(#{{ endpoint_names: {json.dumps(names)} }})"
        if names is not None
        else "develco::custom_pulse_trigger()"
    ]


@extend("ikea.ikeaDotsClick")
def _ikea_dots_click(args):
    if len(args) != 1 or not set(args[0]) <= {"endpointNames", "dotsPrefix"}:
        raise NoMatch
    a = args[0]
    prefix = ", dots_prefix: true" if a.get("dotsPrefix") else ""
    return [f"ikea::dots_click(#{{ endpoint_names: {json.dumps(a.get('endpointNames', []))}{prefix} }})"]


def _adurosmart_remote(name: str, kind: str) -> None:
    """adurosmart.dimmerRemote() / sceneRemote(): remote(actionLookup), its cluster first."""

    @extend(name)
    def translate(args):
        if args:
            raise NoMatch
        return ["local::remote_key_cluster()", f"local::{kind}_remote()"]


_adurosmart_remote("adurosmart.dimmerRemote", "dimmer")
_adurosmart_remote("adurosmart.sceneRemote", "scene")


@extend("adurosmart.electricityMeter")
def _adurosmart_electricity_meter(args):
    """m.electricityMeter with fixed arguments (lib/adurosmart.ts)."""
    if args:
        raise NoMatch
    return [
        generic_extend(
            "m.electricityMeter",
            [
                {
                    "cluster": "electrical",
                    "energy": False,
                    "power": {"multiplier": 1, "divisor": 10, "min": 0, "max": 300, "change": 0.1},
                    "current": {"multiplier": 1, "divisor": 1000, "min": 0, "max": 300, "change": 0.01},
                    "voltage": {"multiplier": 1, "divisor": 100, "min": 0, "max": 300, "change": 0.01},
                }
            ],
        )
    ]
