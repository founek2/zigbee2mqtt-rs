"""A definition's `meta`: validated, as the definition keys and converter / extend options it
becomes (`DefinitionMeta.parse`)."""

import json
import re
from dataclasses import dataclass, field
from typing import Any

from ..dump import Definition
from ..errors import Unsupported
from .conditions import entity_condition, entity_manufacturer_condition
from .converters import TZ
from .datapoints import tuya_datapoints
from .extends.values import voltage_curve
from .script import Fragment

KNOWN = {
    "sinopeAlternateBacklightAutoDim",
    "multiEndpoint",
    "multiEndpointSkip",
    "disableDefaultResponse",
    "disableActionGroup",
    "tuyaDatapoints",
    "tuyaSendCommand",
    "thermostat",
    "battery",
    "omitOptionalLevelAndColorParams",
    "publishDuplicateTransaction",
    "supportsEnhancedHue",
    "pinCodeCount",
    "separateWhite",
    "tuyaColorTempInMireds",
    "tuyaThermostatPreset",
    "tuyaThermostatSystemMode",
    "tuyaThermostatPresetToSystemMode",
    "timeout",
}
# meta.thermostat keys the legacy weekly schedule converters read (`{WEEKLY_SCHEDULE_META}`)
WEEKLY = {
    "weeklyScheduleMaxTransitions": "max_transitions",
    "weeklyScheduleSupportedModes": "supported_modes",
    "weeklyScheduleFirstDayDpId": "first_day_dp",
    "weeklyScheduleConversion": "conversion",
}
# the legacy Tuya thermostat meta (`{TUYA_THERMOSTAT_META:<keys>}`)
TUYA_THERMOSTAT = {
    "presets": "tuyaThermostatPreset",
    "system_modes": "tuyaThermostatSystemMode",
    "preset_to_system_mode": "tuyaThermostatPresetToSystemMode",
}
# sinopeAlternateBacklightAutoDim: crates/devices/definitions/sinop/base/local.rhai picks the lookup by model
LIGHT_KEYS = ("applyRedFix", "moveToLevelWithOnOffDisable", "noOffTransitionWhenOff", "turnsOffAtBrightness1")
COVER_KEYS = {
    "coverInverted": "cover_inverted",
    "coverStateFromTilt": "state_from_tilt",
    "coverPositionTiltDisableReport": "disable_report",
}
LIGHT_SNAKE = {
    "applyRedFix": "apply_red_fix",
    "moveToLevelWithOnOffDisable": "move_to_level_with_on_off_disable",
    "noOffTransitionWhenOff": "no_off_transition_when_off",
    "turnsOffAtBrightness1": "turns_off_at_brightness1",
    "supportsHueAndSaturation": "supports_hue_and_saturation",
}


def _bool_or_condition(meta: dict, key: str) -> bool | str | None:
    """A meta value that is a bool or a function of the entity (a condition map)."""
    v = meta.get(key)
    if isinstance(v, dict) and "fn" in v:
        return entity_condition(v["fn"])
    if v is not None and not isinstance(v, bool):
        raise Unsupported(f"meta {key}")
    return v


def rhai_map(v: Any) -> str:
    """A JSON value as a Rhai literal (object keys quoted)."""
    if isinstance(v, dict):
        return "#{ " + ", ".join(f"{json.dumps(str(k))}: {rhai_map(x)}" for k, x in v.items()) + " }"
    if isinstance(v, list):
        return "[" + ", ".join(rhai_map(x) for x in v) + "]"
    return json.dumps(v)


def _bool(meta: dict, key: str) -> bool | None:
    v = meta.get(key)
    if v is not None and not isinstance(v, bool):
        raise Unsupported(f"meta {key} function")
    return v


@dataclass
class DefinitionMeta:
    raw: dict[str, Any]
    disable_default_response: bool | str | None = None
    datapoints: str | None = None  # the `tuya::datapoints(..)` extend
    dp_base: bool = False  # tuyaBase({dp: true}) brings the datapoint converters
    legacy_light: bool = False  # herdsman's tz.light_* read the light meta themselves
    light: dict[str, Any] = field(default_factory=dict)
    cover: dict[str, bool] = field(default_factory=dict)
    battery_args: str = ""
    dont_map_pi_heating_demand: bool = False
    omit_optional: bool | None = None
    enhanced_hue: bool | str | None = None
    pin_code_count: int | None = None
    timeout: int | None = None
    weekly: dict[str, Any] = field(default_factory=dict)

    @classmethod
    def parse(cls, d: Definition) -> "DefinitionMeta":
        """Validates the meta (Unsupported for what has no Rhai form, in herdsman's key order of
        importance) and applies the light meta to the light extend's arguments."""
        meta = d["meta"] or {}
        m = cls(meta, disable_default_response=_bool_or_condition(meta, "disableDefaultResponse"))
        m.legacy_light = any("{LIGHT_ARGS}" in (TZ.get(n) or "") for n in d["to_zigbee"])
        light_keys = LIGHT_KEYS + (("supportsHueAndSaturation",) if m.legacy_light else ())
        m.light = {k: meta[k] for k in light_keys if k in meta}
        m.parse_datapoints(d)
        m.cover = {k: meta[k] for k in COVER_KEYS if k in meta}
        m.parse_battery(meta.get("battery"))
        thermostat = meta.get("thermostat")
        if thermostat is not None and set(thermostat) - {"dontMapPIHeatingDemand", *WEEKLY}:
            raise Unsupported(f"meta thermostat {sorted(thermostat)}")
        m.weekly = {WEEKLY[k]: v for k, v in (thermostat or {}).items() if k in WEEKLY}
        # meta.timeout, read by utils.getOptions: the script's `timeout`
        m.timeout = meta.get("timeout")
        if m.timeout is not None and not isinstance(m.timeout, int):
            raise Unsupported("meta timeout")
        m.dont_map_pi_heating_demand = bool((thermostat or {}).get("dontMapPIHeatingDemand"))
        if any(not isinstance(v, bool) for v in m.cover.values()):
            raise Unsupported(f"meta function {sorted(m.cover)}")
        m.omit_optional = _bool(meta, "omitOptionalLevelAndColorParams")
        m.enhanced_hue = _bool_or_condition(meta, "supportsEnhancedHue")
        m.pin_code_count = meta.get("pinCodeCount")
        if m.pin_code_count is not None and not isinstance(m.pin_code_count, int):
            raise Unsupported("meta pinCodeCount")
        if set(meta) - KNOWN - set(m.light) - set(m.cover):
            raise Unsupported(f"meta {sorted(set(meta))}")
        m.apply_light(d)
        return m

    def parse_datapoints(self, d: Definition) -> None:
        meta = self.raw
        send_command = meta.get("tuyaSendCommand")
        dp_extends = any(e["name"].startswith("tuya.dp") or e["name"] == "tuya.combineActions" for e in d["extend"])
        if send_command is not None and (
            not isinstance(send_command, str) or ("tuyaDatapoints" not in meta and not dp_extends)
        ):
            raise Unsupported("meta tuyaSendCommand")
        if "tuyaDatapoints" in meta:
            self.datapoints = tuya_datapoints(meta["tuyaDatapoints"], send_command)
        self.dp_base = any(e["name"] == "tuya.tuyaBase" and e["args"] and e["args"][0].get("dp") for e in d["extend"])
        if self.datapoints and "tuya.fz.datapoints" not in d["from_zigbee"] and not self.dp_base:
            raise Unsupported("tuyaDatapoints without tuya.fz.datapoints / tuyaBase({dp: true})")

    def parse_battery(self, battery: Any) -> None:
        """meta.battery, read by fz.battery (also the one of m.battery) and the Lumi converters."""
        if battery is None:
            return
        if not isinstance(battery, dict) or set(battery) - {"voltageToPercentage", "dontDividePercentage"}:
            raise Unsupported(f"meta battery {battery}")
        parts = []
        if "voltageToPercentage" in battery:
            parts.append(f"voltage_to_percentage: {voltage_curve(battery['voltageToPercentage'])}")
        if battery.get("dontDividePercentage"):
            parts.append("dont_divide_percentage: true")
        self.battery_args = ", ".join(parts)

    def apply_light(self, d: Definition) -> None:
        """m.light's turnsOffAtBrightness1 & co only set the meta: the meta is the light extend's
        argument (the legacy light converters take it as options instead: `{LIGHT_ARGS}`)."""
        if not self.light:
            return
        for k, v in list(self.light.items()):
            if isinstance(v, dict) and "fn" in v and k == "moveToLevelWithOnOffDisable":
                self.light[k] = {"condition": entity_manufacturer_condition(v["fn"])}
            elif not isinstance(v, bool):
                raise Unsupported(f"meta function {k}")
        lights = [e for e in d["extend"] if e["name"] in ("tuya.tuyaLight", "m.light")]
        if self.legacy_light and lights:
            raise Unsupported("legacy light converters next to a light extend")
        if self.legacy_light:
            return
        if len(lights) != 1:
            raise Unsupported(f"meta {sorted(self.light)} without one light extend")
        a = dict(lights[0]["args"][0]) if lights[0]["args"] else {}
        for k, v in self.light.items():
            if k == "applyRedFix":
                if a.get("color"):
                    c = {} if a["color"] is True else dict(a["color"])
                    c["applyRedFix"] = v
                    a["color"] = c
            else:
                a[k] = v
        lights[0]["args"] = [a]

    def fill(self, rhai: str) -> str:
        """A converter with the meta it reads (`{COVER_META}` & co, converters.py)."""
        cover = ", ".join(f"{COVER_KEYS[k]}: true" for k, v in self.cover.items() if v)
        light_meta = ""
        for k in ("moveToLevelWithOnOffDisable", "noOffTransitionWhenOff"):
            v = self.light.get(k)
            snake = re.sub(r"([A-Z0-9])", lambda m: "_" + m.group(1).lower(), k)
            if isinstance(v, dict):
                light_meta += f", {snake}: {v['condition']}"
            elif v:
                light_meta += f", {snake}: true"
        light_args = ", ".join(
            f"{LIGHT_SNAKE[k]}: {v['condition'] if isinstance(v, dict) else 'true'}" for k, v in self.light.items() if v
        )
        slots = {
            "{COVER_META}": f"#{{ {cover} }}" if cover else "",
            "{BATTERY_META}": f"#{{ {self.battery_args} }}" if self.battery_args else "",
            "{THERMOSTAT_META}": "#{ dont_map_pi_heating_demand: true }" if self.dont_map_pi_heating_demand else "",
            "{LIGHT_META}": light_meta,
            "{LIGHT_ARGS}": f"#{{ {light_args} }}" if light_args else "",
        }
        for slot, value in slots.items():
            rhai = rhai.replace(slot, value)
        rhai = rhai.replace("{WEEKLY_SCHEDULE_META}", rhai_map(self.weekly))
        return re.sub(
            r"\{TUYA_THERMOSTAT_META:([\w,]+)\}",
            lambda mt: rhai_map(
                {k: self.raw[TUYA_THERMOSTAT[k]] for k in mt.group(1).split(",") if TUYA_THERMOSTAT[k] in self.raw}
            ),
            rhai,
        )

    def apply_to_extends(self, exts: list[Fragment]) -> list[Fragment]:
        """The extends that read the definition's meta: m.battery (meta.battery), m.windowCovering
        (tz.cover_position_tilt reads coverPositionTiltDisableReport)."""
        if self.battery_args:
            exts = [self._battery(x) if isinstance(x, str) else x for x in exts]
        if self.cover.get("coverPositionTiltDisableReport") and set(self.cover) == {"coverPositionTiltDisableReport"}:
            wc = [i for i, x in enumerate(exts) if isinstance(x, str) and x.startswith("window_covering(#{ ")]
            if len(wc) == 1:
                exts[wc[0]] = str(exts[wc[0]]).replace(
                    "window_covering(#{ ", "window_covering(#{ disable_report: true, ", 1
                )
                self.cover = {}
        return exts

    def _battery(self, x: str) -> str:
        if x == "battery()":
            return f"battery(#{{ {self.battery_args} }})"
        if x.startswith("battery(#{ ") and "voltage_to_percentage" not in x and "dont_divide" not in x:
            return x.replace("battery(#{ ", f"battery(#{{ {self.battery_args}, ", 1)
        return x
