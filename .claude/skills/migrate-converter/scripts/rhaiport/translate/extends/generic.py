"""herdsman's modern extends with a native equivalent taking the same options: m.numeric,
m.binary, m.battery, m.temperature, ... (EXTEND_ARGS: herdsman option -> Rhai key and value
converter), presets of m.numeric (NUMERIC_PRESETS), and the m.* extends with a form of their own."""

import json
import re
from typing import Any

from ...errors import Unsupported
from ...rhai import call, plain, q, rhai_map
from ..configure import function_steps
from ..exposes import expose
from ..script import DeviceType, Fragment, Poll
from . import meter
from .registry import NoMatch, extend, first_arg, no_args
from .values import (
    ArgTable,
    access_value,
    attribute_value,
    ias_endpoint_id,
    illuminance_scale,
    lookup_value,
    manufacturer_value,
    manufacturer_zone_attributes,
    numeric_scale,
    parse_value,
    reporting_value,
    validate_value,
    voltage_curve,
    zone_status_reporting,
)

ATTRIBUTE_ARGS: ArgTable = {
    "name": ("name", q),
    "cluster": ("cluster", lambda v: q(str(v)) if isinstance(v, str) else str(v)),
    "attribute": ("attribute", attribute_value),
    # one description per endpoint as a list
    "description": ("description", lambda v: plain(v) if isinstance(v, list) else q(v)),
    "access": ("access", access_value),
    "entityCategory": ("entity_category", q),
    "label": ("label", q),
    "zigbeeCommandOptions": ("manufacturer_code", manufacturer_value),
    "reporting": ("reporting", reporting_value),
    # m.binary also takes a list (one expose per endpoint)
    "endpointName": ("endpoint_name", lambda v: plain(v) if isinstance(v, list) else q(v)),
    "endpointNames": ("endpoint_names", plain),
    # one per endpoint as a list
    "homeassistant": (
        "homeassistant",
        lambda v: f"[{', '.join(map(rhai_map, v))}]" if isinstance(v, list) else rhai_map(v),
    ),
}
# m.numeric's arguments that may be a list, one value per endpoint
PER_ENDPOINT = {"name", "label", "unit", "valueMin", "valueMax", "valueStep", "precision"}
EXTEND_ARGS: dict[str, tuple[str, ArgTable]] = {
    "m.numeric": (
        "numeric",
        {
            **ATTRIBUTE_ARGS,
            "valueMin": ("value_min", plain),
            "valueMax": ("value_max", plain),
            "valueStep": ("value_step", plain),
            "unit": ("unit", q),
            "scale": ("scale", numeric_scale),
            "precision": ("precision", plain),
        },
    ),
    "m.binary": ("binary", {**ATTRIBUTE_ARGS, "valueOn": ("value_on", plain), "valueOff": ("value_off", plain)}),
    "m.enumLookup": ("enum_lookup", {**ATTRIBUTE_ARGS, "lookup": ("lookup", lookup_value)}),
    "m.text": ("text", {**ATTRIBUTE_ARGS, "validate": ("validate", validate_value)}),
    "m.thermostatUi": (
        "thermostat_ui",
        {"endpointNames": ("endpoint_names", plain), "reporting": ("reporting", plain)},
    ),
    "m.fanControl": (
        "fan_control",
        {"endpointNames": ("endpoint_names", plain), "reporting": ("reporting", plain)},
    ),
    "m.battery": (
        "battery",
        {
            "voltage": ("voltage", plain),
            "percentage": ("percentage", plain),
            "lowStatus": ("low_status", plain),
            "percentageReporting": ("percentage_reporting", plain),
            "voltageReporting": ("voltage_reporting", plain),
            "dontDividePercentage": ("dont_divide_percentage", plain),
            "percentageReportingConfig": ("percentage_reporting_config", reporting_value),
            "voltageReportingConfig": ("voltage_reporting_config", reporting_value),
            "lowStatusReportingConfig": ("low_status_reporting_config", reporting_value),
            "voltageToPercentage": ("voltage_to_percentage", voltage_curve),
        },
    ),
    "m.temperature": (
        "temperature",
        {
            "reporting": ("reporting", reporting_value),
            "valueMin": ("value_min", plain),
            "valueMax": ("value_max", plain),
        },
    ),
    "m.humidity": (
        "humidity",
        {
            "reporting": ("reporting", reporting_value),
            "valueMin": ("value_min", plain),
            "valueMax": ("value_max", plain),
        },
    ),
    "m.pressure": ("pressure", {"reporting": ("reporting", reporting_value)}),
    "m.illuminance": (
        "illuminance",
        {
            "reporting": ("reporting", reporting_value),
            "access": ("access", access_value),
            "endpointNames": ("endpoint_names", plain),
            "scale": ("scale", illuminance_scale),
        },
    ),
    "m.iasZoneAlarm": (
        "ias_zone_alarm",
        {
            "zoneType": ("zone_type", q),
            "zoneAttributes": ("zone_attributes", plain),
            "zoneStatusReporting": ("zone_status_reporting", zone_status_reporting),
            "description": ("description", q),
            "invertAlarm": ("invert_alarm", plain),
            "alarmTimeout": ("alarm_timeout", plain),
            "endpointId": ("endpoint_id", ias_endpoint_id),
            "manufacturerZoneAttributes": ("manufacturer_zone_attributes", manufacturer_zone_attributes),
        },
    ),
    "m.commandsOnOff": (
        "commands_on_off",
        {"commands": ("commands", plain), "bind": ("bind", plain), "endpointNames": ("endpoint_names", plain)},
    ),
    "m.commandsLevelCtrl": (
        "commands_level_ctrl",
        {"commands": ("commands", plain), "bind": ("bind", plain), "endpointNames": ("endpoint_names", plain)},
    ),
    "m.commandsColorCtrl": (
        "commands_color_ctrl",
        {"commands": ("commands", plain), "bind": ("bind", plain), "endpointNames": ("endpoint_names", plain)},
    ),
    "m.commandsWindowCovering": (
        "commands_window_covering",
        {"commands": ("commands", plain), "bind": ("bind", plain), "endpointNames": ("endpoint_names", plain)},
    ),
    "m.commandsScenes": (
        "commands_scenes",
        {"commands": ("commands", plain), "bind": ("bind", plain), "endpointNames": ("endpoint_names", plain)},
    ),
    "m.quirkAddEndpointCluster": (
        "quirk_add_endpoint_cluster",
        {
            "endpointID": ("endpoint_id", plain),
            "inputClusters": ("input_clusters", plain),
            "outputClusters": ("output_clusters", plain),
        },
    ),
    "m.pollControl": (
        "poll_control",
        {
            "longPollInterval": ("long_poll_interval", plain),
            "checkinInterval": ("checkin_interval", plain),
            "endpointId": ("endpoint_id", plain),
        },
    ),
    "m.occupancy": (
        "occupancy",
        {
            "endpointNames": ("endpoint_names", plain),
            "reporting": ("reporting", plain),
            "reportingConfig": ("reporting_config", reporting_value),
            "pirConfig": ("pir_config", plain),
        },
    ),
    "m.bindCluster": (
        "bind_cluster",
        {"cluster": ("cluster", q), "clusterType": ("cluster_type", q), "endpointNames": ("endpoint_names", plain)},
    ),
    "m.actionEnumLookup": (
        "action_enum_lookup",
        {
            "cluster": ("cluster", q),
            "attribute": ("attribute", attribute_value),
            "actionLookup": ("action_lookup", lookup_value),
            "endpointNames": ("endpoint_names", plain),
            "buttonLookup": ("button_lookup", lookup_value),
            "extraActions": ("extra_actions", plain),
            "commands": ("commands", plain),
            "parse": ("parse", parse_value),
        },
    ),
}


# modernExtend presets that are `numeric({defaults, ...args})`: expanded when the dedicated
# native extend doesn't take the arguments.
_MINUTE_HOUR = {"min": "10_SECONDS", "max": "1_HOUR"}
NUMERIC_PRESETS: dict[str, dict[str, Any]] = {
    "m.co2": {
        "name": "co2",
        "cluster": "msCO2",
        "label": "CO2",
        "attribute": "measuredValue",
        "reporting": {**_MINUTE_HOUR, "change": 0.00005},
        "description": "Measured value",
        "unit": "ppm",
        "scale": 0.000001,
        "access": "STATE_GET",
    },
    "m.soilMoisture": {
        "name": "soil_moisture",
        "cluster": "msSoilMoisture",
        "attribute": "measuredValue",
        "reporting": {**_MINUTE_HOUR, "change": 100},
        "description": "Measured soil moisture value",
        "unit": "%",
        "scale": 100,
        "access": "STATE_GET",
    },
    "m.deviceTemperature": {
        "name": "device_temperature",
        "cluster": "genDeviceTempCfg",
        "attribute": "currentTemperature",
        "reporting": False,
        "description": "Temperature of the device",
        "unit": "°C",
        "access": "STATE_GET",
        "entityCategory": "diagnostic",
    },
    "m.temperature": {
        "name": "temperature",
        "cluster": "msTemperatureMeasurement",
        "attribute": "measuredValue",
        "reporting": {**_MINUTE_HOUR, "change": 100},
        "description": "Measured temperature value",
        "unit": "°C",
        "scale": 100,
        "access": "STATE_GET",
    },
    "m.pressure": {
        "name": "pressure",
        "cluster": "msPressureMeasurement",
        "attribute": "measuredValue",
        "reporting": {**_MINUTE_HOUR, "change": 5},
        "description": "The measured atmospheric pressure",
        "unit": "hPa",
        "scale": 1,
        "access": "STATE_GET",
    },
    "m.pm25": {
        "name": "pm25",
        "cluster": "pm25Measurement",
        "attribute": "measuredValue",
        "reporting": {**_MINUTE_HOUR, "change": 1},
        "description": "Measured PM2.5 (particulate matter) concentration",
        "unit": "µg/m³",
        "access": "STATE_GET",
    },
    "m.humidity": {
        "name": "humidity",
        "cluster": "msRelativeHumidity",
        "attribute": "measuredValue",
        "reporting": {**_MINUTE_HOUR, "change": 100},
        "description": "Measured relative humidity",
        "unit": "%",
        "scale": 100,
        "access": "STATE_GET",
    },
}

EXTEND_ARGS["m.electricityMeter"] = ("electricity_meter", meter.ELECTRICITY_METER_ARGS)
EXTEND_ARGS["m.gasMeter"] = ("gas_meter", meter.GAS_METER_ARGS)


def generic_extend(name, args):
    fn, table = EXTEND_ARGS[name]
    if not args:
        return f"{fn}()"
    if len(args) != 1 or not isinstance(args[0], dict):
        raise Unsupported(f"{name} arguments")
    parts = []
    for k, v in args[0].items():
        if k not in table:
            raise Unsupported(f"{name} {k}")
        key, conv = table[k]
        # herdsman's m.numeric takes a list per endpoint for these; ours only for `description`
        # and `homeassistant`
        if name == "m.numeric" and k in PER_ENDPOINT and isinstance(v, list):
            raise Unsupported(f"{name} {k} per endpoint")
        if k == "zigbeeCommandOptions" and v == {}:  # no options: the same as leaving it out
            continue
        if key is None:  # a value that is the default: validated, then left out
            conv(v)
            continue
        # {manufacturerCode, disableDefaultResponse} (lib/lumi.ts manufacturerOptions.lumi)
        if k == "zigbeeCommandOptions" and isinstance(v, dict) and isinstance(v.get("disableDefaultResponse"), bool):
            parts.append(f"disable_default_response: {json.dumps(v['disableDefaultResponse'])}")
            v = {x: y for x, y in v.items() if x != "disableDefaultResponse"}
            if not v:
                continue
        value = conv(v)
        if value is None:  # the default after all (a copy of herdsman's converter)
            continue
        parts.append(f"{key}: {value}")
    return f"{fn}(#{{ {', '.join(parts)} }})" if parts else f"{fn}()"


def custom_commands(commands):
    """herdsman's `commands` / `commandsResponse` of a custom cluster as `custom_cluster`'s
    option: `#{ name: #{ id, parameters: [..], response } }`, the parameters with herdsman's
    keys."""
    out = []
    for name, c in commands.items():
        if not isinstance(c, dict) or "ID" not in c:
            raise Unsupported("custom cluster command")
        parts = [f"id: {c['ID']}", f"parameters: {rhai_map(c.get('parameters') or [])}"]
        parts += [f"{k}: {json.dumps(c[k])}" for k in ("response", "required") if k in c]
        out.append(f"{q(name)}: #{{ {', '.join(parts)} }}")
    return "#{ " + ", ".join(out) + " }"


def custom_cluster(args):
    """m.deviceAddCustomCluster(name, {ID, attributes, manufacturerCode, commands,
    commandsResponse})."""
    name, c = args[0], args[1]
    attrs = []
    for key, a in c.get("attributes", {}).items():
        if not isinstance(a, dict) or "ID" not in a or "type" not in a:
            raise Unsupported("custom cluster attribute")
        extra = ""
        # herdsman's attribute fields, published in `bridge/definitions`
        for hc_key, rhai_key in (
            ("manufacturerCode", "manufacturer_code"),
            ("write", "write"),
            ("report", "report"),
            ("scene", "scene"),
            ("required", "required"),
            ("min", "min"),
            ("max", "max"),
            ("maxLen", "max_len"),
            ("default", '"default"'),  # a reserved word in Rhai
        ):
            value = a.get(hc_key)
            if value is None:
                continue
            if hc_key in ("min", "max") and not isinstance(value, int):
                raise Unsupported(f"custom cluster attribute {hc_key} {value!r}")
            extra += f", {rhai_key}: {rhai_map(value)}"
        attrs.append(f"{q(key)}: #{{ id: {a['ID']}, type: {a['type']}{extra} }}")
    # the cluster's own code: the default of reads, writes and commands without one
    options = []
    code = c.get("manufacturerCode")
    if code is not None:
        options.append(f"manufacturer_code: {code}")
    for key, rhai_key in (("commands", "commands"), ("commandsResponse", "commands_response")):
        if c.get(key):
            options.append(f"{rhai_key}: {custom_commands(c[key])}")
    opts = f", #{{ {', '.join(options)} }}" if options else ""
    return f"custom_cluster({q(name)}, {c['ID']}, #{{ {', '.join(attrs)} }}{opts})"


def m_on_off(args):
    a = args[0] if args else {}
    parts = []
    for k, v in a.items():
        if k == "powerOnBehavior":
            parts.append(f"power_on_behavior: {json.dumps(v)}")
        elif k == "endpointNames":
            parts.append(f"endpoint_names: {json.dumps(v)}")
        elif k in ("configureReporting", "skipDuplicateTransaction"):
            snake = re.sub(r"([A-Z])", lambda m: "_" + m.group(1).lower(), k)
            parts.append(f"{snake}: {json.dumps(v)}")
        elif k == "description":
            parts.append(f"description: {q(v)}")
        elif k == "ota":
            pass  # the definition's `ota` (dumped from the prepared definition)
        else:
            raise Unsupported(f"m.onOff {k}")
    return "on_off(#{ " + ", ".join(parts) + " })" if parts else "on_off()"


@extend("m.deviceAddCustomCluster")
def _custom_cluster(args):
    return [custom_cluster(args)]


@extend("m.onOff")
def _on_off(args):
    return [m_on_off(args)]


@extend("m.iasWarning")
def _ias_warning(args):
    a = first_arg(args)
    if len(args) > 1 or set(a) - {"reversePayload", "maxDuration"}:
        raise Unsupported(f"m.iasWarning {sorted(a)}")
    parts = []
    if a.get("reversePayload"):
        parts.append("reverse_payload: true")
    md = a.get("maxDuration")
    if isinstance(md, dict):
        if set(md) - {"min", "max"}:
            raise Unsupported(f"m.iasWarning maxDuration {md}")
        parts.append("max_duration: " + rhai_map(md))
    elif md:
        parts.append("max_duration: true")
    return [call("ias_warning", parts)]


@extend("m.linkQuality")
def _link_quality(args):
    a = first_arg(args)
    if set(a) - {"reporting", "attribute", "reportingConfig"}:
        raise Unsupported(f"m.linkQuality {sorted(a)}")
    parts = []
    if a.get("reporting"):
        parts.append("reporting: true")
        if "attribute" in a:
            parts.append(f"attribute: {q(a['attribute'])}")
        if "reportingConfig" in a:
            parts.append(f"reporting_config: {reporting_value(a['reportingConfig'])}")
    return [call("link_quality", parts)]


@extend("m.forceDeviceType")
def _force_device_type(args):
    """m.forceDeviceType({type}): the definition key `device_type`."""
    if len(args) != 1 or set(args[0]) != {"type"}:
        raise NoMatch
    return [DeviceType(args[0]["type"])]


@extend("m.quirkCheckinInterval")
def _quirk_checkin_interval(args):
    if len(args) != 1:
        raise NoMatch
    return [f"quirk_checkin_interval({json.dumps(args[0])})"]


def _plain_extend(name: str, rhai: str) -> None:
    """An extend without arguments -> its native extend."""

    @extend(name)
    def translate(args):
        no_args(args)
        return [rhai]


_plain_extend("m.reconfigureReportingsOnDeviceAnnounce", "reconfigure_reportings_on_device_announce()")
_plain_extend("m.skipDefaultResponse", "skip_default_response()")
_plain_extend("m.iasArmCommandDefaultResponse", "ias_arm_command_default_response()")
_plain_extend("m.lightingBallast", "lighting_ballast()")


@extend("m.iasGetPanelStatusResponse")
def _ias_get_panel_status_response(args):
    if not args:
        return ["ias_get_panel_status_response()"]
    if len(args) == 1 and set(args[0]) <= {"audiblenotif"}:
        return [f"ias_get_panel_status_response(#{{ audiblenotif: {json.dumps(args[0]['audiblenotif'])} }})"]
    raise NoMatch


@extend("m.ignoreClusterReport")
def _ignore_cluster_report(args):
    """An empty converter: herdsman only skips its "no converter" log."""
    if len(args) != 1 or set(args[0]) != {"cluster"}:
        raise NoMatch
    return []


@extend("m.lock")
def _lock(args):
    a = args[0]
    keys = {
        "endpointNames": "endpoint_names",
        "pinCodeCount": "pin_code_count",
        "readPinCodeOnProgrammingEvent": "read_pin_code_on_programming_event",
    }
    if set(a) - set(keys):
        raise Unsupported(f"m.lock {sorted(set(a) - set(keys))}")
    return ["lock(#{ " + ", ".join(f"{keys[k]}: {json.dumps(v)}" for k, v in a.items()) + " })"]


@extend("m.windowCovering")
def _window_covering(args):
    a = args[0]
    keys = {
        "controls": "controls",
        "stateSource": "state_source",
        "configureReporting": "configure_reporting",
        "coverInverted": "cover_inverted",
        "coverMode": "cover_mode",
        "endpointNames": "endpoint_names",
    }
    if set(a) - set(keys):
        raise Unsupported(f"m.windowCovering {sorted(set(a) - set(keys))}")
    return ["window_covering(#{ " + ", ".join(f"{keys[k]}: {json.dumps(v)}" for k, v in a.items()) + " })"]


@extend("m.writeTimeDaily")
def _write_time_daily(args):
    """A daily poll writing genTime `time`."""
    if len(args) != 1 or set(args[0]) != {"endpointId"}:
        raise NoMatch
    return [Poll("#{ interval: 86400, actions: [zcl::write_local_time(%d)] }" % args[0]["endpointId"])]


def endpoints_list(eps) -> str:
    return "[" + ", ".join(f"[{q(k)}, {v}]" for k, v in eps.items()) + "]"


@extend("m.deviceEndpoints")
def _device_endpoints(args):
    a = args[0]
    extra = ""
    if "multiEndpointSkip" in a:
        extra = f", multi_endpoint_skip: {json.dumps(a['multiEndpointSkip'])}"
    if set(a) - {"endpoints", "multiEndpointSkip"}:
        raise Unsupported("deviceEndpoints args")
    return [f"device_endpoints(#{{ endpoints: {endpoints_list(a['endpoints'])}{extra} }})"]


@extend("m.identify")
def _identify(args):
    a = first_arg(args)
    if set(a) - {"isSleepy", "endpointNames"}:
        raise Unsupported("identify args")
    parts = (["is_sleepy: true"] if a.get("isSleepy") else []) + (
        [f"endpoint_names: {json.dumps(a['endpointNames'])}"] if a.get("endpointNames") else []
    )
    return [call("identify", parts)]


@extend("m.forcePowerSource")
def _force_power_source(args):
    return [f"force_power_source({q(args[0]['powerSource'])})"]


@extend("m.poll")
def _poll(args):
    return [m_poll(args[0])]


def m_poll(a) -> Fragment:
    """m.poll({key, defaultIntervalSeconds, poll, option, optionKey}): the poll function's steps
    as actions; with an option, an extend with the option and the poll (interval from the option
    `optionKey`, default `<key>_poll_interval`), else a poll of the definition."""
    if set(a) - {"key", "defaultIntervalSeconds", "poll", "option", "optionKey"} or not isinstance(a.get("poll"), dict):
        raise Unsupported(f"m.poll {sorted(a)}")
    src = a["poll"]["fn"].strip()
    m = re.match(r"(?:async )?\(device(?:, options)?\) => (\{.*\}|await .*|[^{].*)$", src, re.S)
    if not m:
        raise Unsupported("m.poll function")
    body = m.group(1)
    body = body[1:-1] if body.startswith("{") else body + ";"
    # `if (!ep) return;` / `if (ep == null) { return; }`: a missing endpoint fails the request
    body = re.sub(r"if \(!?\w+(?: == null)?\)\s*(?:\{\s*return;\s*\}|return;)", "", body)
    c = function_steps(body)
    if c.device_type or not c.lines:
        raise Unsupported("m.poll body")
    if "option" not in a:
        return Poll("#{ interval: %d, actions: [%s] }" % (a["defaultIntervalSeconds"], ", ".join(c.lines)))
    option_key = a.get("optionKey", f"{a['key']}_poll_interval")
    actions = "".join(f"\n                {x}," for x in c.lines)
    return (
        f"extend(#{{\n            options: [{expose(a['option']['expose'])}],\n"
        f"            poll: #{{ interval: {a['defaultIntervalSeconds']}, option: {q(option_key)}, actions: [{actions}\n"
        f"            ] }},\n        }})"
    )
