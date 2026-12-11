"""lib/tuya.ts modern extends -> the native `tuya::` extends."""

import json

from ...errors import Unsupported
from ...rhai import call, q
from ..conditions import device_condition, value_or_predicate
from .registry import extend, first_arg, no_args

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
