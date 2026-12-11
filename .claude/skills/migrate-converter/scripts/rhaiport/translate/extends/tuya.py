"""lib/tuya.ts modern extends -> the native `tuya::` extends."""

import json
from typing import Any

from ...dump import Extend
from ...errors import Unsupported
from ...rhai import call, plain, q, rhai_map
from .. import exposes
from ..conditions import device_condition, value_or_predicate
from ..context import current
from .registry import NoMatch, extend, first_arg, no_args

ONOFF_KEYS = {
    "endpoints": "endpoints",
    "onOffCountdown": "on_off_countdown",
    "switchType": "switch_type",
    "indicatorMode": "indicator_mode",
    "backlightModeOffOn": "backlight_mode_off_on",
    "powerOnBehavior2": "power_on_behavior2",
    "powerOutageMemory": "power_outage_memory",
    "childLock": "child_lock",
    "inchingSwitch": "inching_switch",
    "backlightModeOffNormalInverted": "backlight_mode_off_normal_inverted",
    "electricalMeasurements": "electrical_measurements",
    "switchMode": "switch_mode",
    "indicatorModeNoneRelayPos": "indicator_mode_none_relay_pos",
    "backlightModeLowMediumHigh": "backlight_mode_low_medium_high",
    "switchTypeButton": "switch_type_button",
    "powerOnBehavior3": "power_on_behavior3",
    "powerOnBehavior": "power_on_behavior",
    "switchTypeCurtain": "switch_type_curtain",
}


def tuya_on_off(args):
    a = args[0] if args else {}
    parts = []
    for k, v in a.items():
        if k == "electricalMeasurementsFzConverter":
            if "TS011F" not in json.dumps(v) and "electrical_measurement.convert" not in json.dumps(v):
                raise Unsupported("electricalMeasurementsFzConverter")
            continue
        if k not in ONOFF_KEYS:
            raise Unsupported(f"tuyaOnOff {k}")
        parts.append(f"{ONOFF_KEYS[k]}: {value_or_predicate(v)}")
    if "electricalMeasurementsFzConverter" in a:
        parts = [
            p if not p.startswith("electrical_measurements:") else 'electrical_measurements: "ts011f"' for p in parts
        ]
    return "tuya::on_off(#{ " + ", ".join(parts) + " })" if parts else "tuya::on_off(#{})"


def tuya_base(args):
    a = args[0] if args else {}
    keys = {
        "bindBasicOnConfigure": "bind_basic_on_configure",
        "forceTimeUpdates": "force_time_updates",
        "queryOnConfigure": "query_on_configure",
        "timeStart": "time_start",
        "queryOnDeviceAnnounce": "query_on_device_announce",
        "queryIntervalSeconds": "query_interval_seconds",
    }
    parts = []
    for k, v in a.items():
        if k == "dp":
            continue
        if k == "queryOnDeviceAnnounce" and isinstance(v, dict) and "fn" in v:
            parts.append(f"{keys[k]}: {device_condition(v['fn'])}")
            continue
        if k not in keys:
            raise Unsupported(f"tuyaBase {k}")
        parts.append(f"{keys[k]}: {json.dumps(v)}")
    return "tuya::base(#{ " + ", ".join(parts) + " })" if parts else "tuya::base()"


@extend("tuya.tuyaBase")
def _base(args):
    return [tuya_base(args)]


@extend("tuya.tuyaOnOff")
def _on_off(args):
    return [tuya_on_off(args)]


@extend("tuya.tuyaLedIndicator")
def _led_indicator(args):
    no_args(args)
    return ["tuya::led_indicator()"]


@extend("tuya.tuyaCoverSwitchType")
def _cover_switch_type(args):
    no_args(args)
    return ["tuya::cover_switch_type()"]


@extend("tuya.tuyaMagicPacket")
def _magic_packet(args):
    return ["tuya::magic_packet()"]


@extend("tuya.electricityMeasurementPoll")
def _electricity_measurement_poll(args):
    a = first_arg(args)
    parts = []
    for k, key in (("electricalMeasurement", "electrical_measurement"), ("metering", "metering")):
        if k in a:
            v = a[k]
            parts.append(f"{key}: {device_condition(v['fn']) if isinstance(v, dict) else json.dumps(v)}")
    if "optionDescription" in a:
        parts.append(f"option_description: {q(a['optionDescription'])}")
    if set(a) - {"electricalMeasurement", "metering", "optionDescription"}:
        raise Unsupported("electricityMeasurementPoll args")
    return [call("tuya::electricity_measurement_poll", parts)]


WEATHER_KEYS = {
    "includeCurrentWeather": "include_current_weather",
    "numberOfForecastDays": "number_of_forecast_days",
    "correctForNegativeValues": "correct_for_negative_values",
    "weatherConditionMap": "weather_condition_map",
}


@extend("tuya.tuyaWeatherForecast")
def _weather_forecast(args):
    a = first_arg(args)
    if set(a) - set(WEATHER_KEYS):
        raise Unsupported(f"tuya.tuyaWeatherForecast {sorted(set(a) - set(WEATHER_KEYS))}")

    def value(k, v):
        if k == "weatherConditionMap":
            return "#{ " + ", ".join(f"{n}: {i}" for n, i in v.items()) + " }"
        return json.dumps(v)

    return [call("tuya::weather_forecast", [f"{WEATHER_KEYS[k]}: {value(k, v)}" for k, v in a.items()])]


# --- datapoint extends (tuya.modernExtend.dp*: vendors::tuya::dp_extends) -------------------
# The presets (dpOnOff, dpBattery, dpTemperature, ...) come as their dpBinary / dpEnumLookup /
# dpNumeric call (dump.js `inner`), so only these are translated.

DP_KEYS = {
    "name": "name",
    "dp": "dp",
    "type": "type",
    "description": "description",
    "readOnly": "read_only",
    "endpoint": "endpoint",
    "unit": "unit",
    "valueMin": "value_min",
    "valueMax": "value_max",
    "valueStep": "value_step",
    "scale": "scale",
    "lookup": "lookup",
    "valueOn": "value_on",
    "valueOff": "value_off",
    "expose": "expose",
    "skip": "skip",
}


def without_endpoint(e: dict[str, Any]) -> dict[str, Any]:
    """An expose argument as the extend got it: herdsman's `withEndpoint` changes the object the
    caller passed, so the dump has it with the endpoint, which the extend adds again."""
    ep = e.get("endpoint")
    if not ep:
        return e
    suffix = f"_{ep}"

    def strip(x: dict[str, Any]) -> dict[str, Any]:
        out = {k: v for k, v in x.items() if k != "endpoint"}
        if isinstance(out.get("property"), str) and out["property"].endswith(suffix):
            out["property"] = out["property"][: -len(suffix)]
        return out

    out = strip(e)
    if "features" in out:
        out["features"] = [strip(f) for f in out["features"]]
    return out


def dp_value(k: str, v: Any) -> str:
    if k == "expose":
        if not isinstance(v, dict) or "expose" not in v:
            raise Unsupported(f"dp extend expose {v}")
        return exposes.expose(without_endpoint(v["expose"]))
    if k == "skip":
        if v != {"skip": "state_on_and_brightness_present"}:
            raise Unsupported(f"dp extend skip {v}")
        return q(v["skip"])
    if k == "lookup":
        if not all(isinstance(x, (int, float, bool, str)) for x in v.values()):
            raise Unsupported(f"dp extend lookup {v}")
        return rhai_map(v)
    if isinstance(v, dict):
        raise Unsupported(f"dp extend {k} {v}")
    if isinstance(v, str):
        return q(v)
    return plain(v)


def dp_parts(a: dict[str, Any], kind: str) -> list[str]:
    if set(a) - set(DP_KEYS):
        raise Unsupported(f"tuya.{kind} {sorted(set(a) - set(DP_KEYS))}")
    parts = [f"{DP_KEYS[k]}: {dp_value(k, v)}" for k, v in a.items()]
    # a Rhai map is sorted by its keys: herdsman's order of the lookup's names comes with the expose
    lookup = a.get("lookup") or {}
    if kind == "dpEnumLookup" and "expose" not in a and list(lookup) != sorted(lookup):
        values = ", ".join(q(n) for n in lookup)
        access = "access::STATE" if a.get("readOnly") else "access::STATE_SET"
        expose = f"e::enum_({q(a['name'])}, {access}, [{values}])"
        if "description" in a:
            expose += f".with_description({q(a['description'])})"
        parts.append(f"expose: {expose}")
    send_command = (current().defn.get("meta") or {}).get("tuyaSendCommand")
    if send_command is not None:
        parts.append(f"send_command: {q(send_command)}")
    return parts


def dp_call(kind: str, fn: str, args: list[Any]) -> str:
    if len(args) != 1 or not isinstance(args[0], dict):
        raise NoMatch
    return call(fn, dp_parts(args[0], kind))


@extend("tuya.dpEnumLookup")
def _dp_enum_lookup(args):
    return [dp_call("dpEnumLookup", "tuya::dp_enum_lookup", args)]


@extend("tuya.dpBinary")
def _dp_binary(args):
    return [dp_call("dpBinary", "tuya::dp_binary", args)]


@extend("tuya.dpNumeric")
def _dp_numeric(args):
    return [dp_call("dpNumeric", "tuya::dp_numeric", args)]


LIGHT_PARTS = {"state", "brightness", "min", "max", "colorTemp"}


@extend("tuya.dpLight")
def _dp_light(args):
    a = first_arg(args)
    if set(a) - LIGHT_PARTS - {"endpoint"}:
        raise Unsupported(f"tuya.dpLight {sorted(set(a) - LIGHT_PARTS - {'endpoint'})}")
    parts = []
    for k, v in a.items():
        if k == "endpoint":
            parts.append(f"endpoint: {q(v)}")
            continue
        sub = {"valueOn": "value_on", "valueOff": "value_off", "dp": "dp", "type": "type"}
        sub |= {"scale": "scale", "skip": "skip", "range": "range"}
        if set(v) - set(sub):
            raise Unsupported(f"tuya.dpLight {k} {sorted(set(v) - set(sub))}")
        fields_ = ", ".join(f"{sub[x]}: {dp_value(x, y)}" for x, y in v.items())
        parts.append(f"{'color_temp' if k == 'colorTemp' else k}: #{{ {fields_} }}")
    send_command = (current().defn.get("meta") or {}).get("tuyaSendCommand")
    if send_command is not None:
        parts.append(f"send_command: {q(send_command)}")
    return [call("tuya::dp_light", parts)]


@extend("tuya.combineActions")
def _combine_actions(args):
    if len(args) != 1 or not isinstance(args[0], list):
        raise NoMatch
    from . import extend as translate  # the package imports this module

    actions = []
    for a in args[0]:
        if not isinstance(a, dict) or "extend" not in a:
            raise Unsupported("tuya.combineActions of an unrecorded extend")
        recorded: Extend = {"name": a["extend"], "args": a["args"]}
        if "inner" in a:
            recorded["inner"] = a["inner"]
        out = translate(recorded)
        if len(out) != 1 or not isinstance(out[0], str):
            raise Unsupported(f"tuya.combineActions of {a['extend']}")
        actions.append(out[0])
    # an item of the definition's `extend` list (indented by 8), one action extend per line
    return ["tuya::combine_actions([" + "".join(f"\n            {a}," for a in actions) + "\n        ])"]


@extend("tuya.tuyaOnOffActionLegacy")
def _on_off_action_legacy(args):
    a = first_arg(args)
    if set(a) - {"actions", "endpointNames"}:
        raise Unsupported(f"tuya.tuyaOnOffActionLegacy {sorted(a)}")
    parts = [f"actions: {plain(a['actions'])}"]
    if "endpointNames" in a:
        parts.append(f"endpoint_names: {plain(a['endpointNames'])}")
    return [call("tuya::on_off_action_legacy", parts)]


@extend("tuya.dpTHZBSettings")
def _dp_thzb_settings(args):
    no_args(args)
    send_command = (current().defn.get("meta") or {}).get("tuyaSendCommand") or "dataRequest"
    return [f"local::dp_thzb_settings({q(send_command)})"]
