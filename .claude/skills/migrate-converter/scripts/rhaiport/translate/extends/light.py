"""m.light / tuya.tuyaLight, and m.light changed by a vendor wrapper (philips.m.light,
ikea.ikeaLight, ledvance, Müller Licht, Gledopto): the vendor's native light."""

import json
import re

from ...errors import Unsupported
from ...rhai import rhai_map
from .registry import extend, first_arg
from .values import reporting_value


def light_args(a, tuya):
    parts = []
    for k, v in a.items():
        if k == "colorTemp":
            inner = []
            if "range" in v:
                inner.append(f"range: {json.dumps(v['range'])}")
            if "startup" in v:
                inner.append(f"startup: {json.dumps(v['startup'])}")
            if set(v) - {"range", "startup"}:
                raise Unsupported(f"light colorTemp {sorted(v)}")
            parts.append("color_temp: #{ " + ", ".join(inner) + " }")
        elif k == "color":
            if isinstance(v, bool):
                parts.append(f"color: {json.dumps(v)}")
            else:
                keys = {"modes": "modes", "applyRedFix": "apply_red_fix", "enhancedHue": "enhanced_hue"}
                if set(v) - set(keys):
                    raise Unsupported(f"light color {sorted(v)}")
                parts.append("color: #{ " + ", ".join(f"{keys[x]}: {json.dumps(y)}" for x, y in v.items()) + " }")
        elif k == "endpointNames":
            parts.append(f"endpoint_names: {json.dumps(v)}")
        elif k == "homeassistant":
            parts.append(f"homeassistant: {rhai_map(v)}")
        elif k == "ota":
            pass  # the definition's `ota` (dumped from the prepared definition)
        elif k == "levelConfig" and isinstance(v, dict) and set(v) <= {"features"}:
            parts.append(
                "level_config: #{" + (f" features: {json.dumps(v['features'])} " if "features" in v else "") + "}"
            )
        elif k == "levelReportingConfig":
            parts.append(f"level_reporting_config: {reporting_value(v)}")
        elif k == "minBrightness" and tuya:
            parts.append(f"min_brightness: {json.dumps(v)}")
        elif isinstance(v, dict) and "condition" in v:
            snake = re.sub(r"([A-Z0-9])", lambda m: "_" + m.group(1).lower(), k)
            parts.append(f"{snake}: {v['condition']}")
        elif k in (
            "effect",
            "configureReporting",
            "moveToLevelWithOnOffDisable",
            "doNotDisturb",
            "colorPowerOnBehavior",
            "turnsOffAtBrightness1",
            "noOffTransitionWhenOff",
            "powerOnBehavior",
        ) or (k == "switchType" and tuya):
            # turnsOffAtBrightness1 -> turns_off_at_brightness1 (no underscore before the digit)
            snake = re.sub(r"([A-Z])", lambda m: "_" + m.group(1).lower(), k)
            parts.append(f"{snake}: {json.dumps(v)}")
        else:
            raise Unsupported(f"{'tuyaLight' if tuya else 'm.light'} {k}")
    fn = "tuya::light" if tuya else "light"
    return f"{fn}(#{{ {', '.join(parts)} }})" if parts else f"{fn}()"


def wrapped_light(e):
    """An m.light changed by a known vendor wrapper -> the native vendor light."""
    diff, args = e.get("diff", {}), e.get("args") or [{}]
    added, removed = diff.get("toZigbee_added", []), diff.get("toZigbee_removed", [])
    if "philips.tz.hue_power_on_behavior" in added:
        # philips.m.light: args are those m.light got (Philips defaults applied)
        a = dict(args[0] if args else {})
        hue_effect, gradient = a.pop("hueEffect", True), a.pop("gradient", None)
        if gradient not in (None, True, False):
            raise Unsupported(f"philips.m.light gradient {gradient}")
        base = light_args(a, False).replace("light(", "philips_light(", 1)
        extra = f"hue_effect: {json.dumps(bool(hue_effect))}" + (", gradient: true" if gradient else "")
        return base[:-3] + ", " + extra + " })" if base.endswith(" })") else base[:-1] + "#{ " + extra + " })"
    if (
        diff.get("onEvent_changed")
        and diff.get("ota")
        and all("willUnfreeze" in x for x in added)
        and set(diff) <= {"toZigbee_added", "toZigbee_removed", "ota", "onEvent_changed", "exposes_changed"}
    ):
        # ikea.ikeaLight: args are those m.light got (IKEA defaults applied); trackFreezing wraps
        # every converter with options, the announce handler restores reporting and options
        a = dict(args[0] if args else {})
        ct = dict(a.get("colorTemp") or {})
        via_color = ct.pop("viaColor", False)
        if "colorTemp" in a:
            a["colorTemp"] = ct
        base = light_args(a, False).replace("light(", "ikea_light(", 1)
        if via_color:
            base = base.replace("color_temp: #{ ", "color_temp: #{ via_color: true, ", 1)
        return base
    others = set(diff) - {"toZigbee_added", "toZigbee_removed", "ota", "configure_changed", "onEvent_changed"}
    if others or diff.get("fromZigbee_added"):
        raise Unsupported(f"MUTATED m.light {sorted(diff)}")
    base = light_args(args[0] if args else {}, False)
    if added == ["ledvance.ledvanceTz.ledvance_commands"] and not removed:
        return base.replace("light(", "ledvance_light(", 1)
    if diff.get("configure_changed") or diff.get("onEvent_changed"):
        raise Unsupported(f"MUTATED m.light {sorted(diff)}")
    if len(added) == 1 and not removed and '"tint_scene"' in added[0]:
        return base.replace("light(", "muller_licht_light(", 1)
    gledopto = {"tz.light_onoff_brightness", "tz.light_color_colortemp", "tz.light_colortemp", "tz.light_color"}
    if (
        removed
        and set(removed) <= gledopto
        and len(added) == len(removed)
        and all("* 3.3" in a or "gledopto_light_color" in a for a in added)
    ):
        return base.replace("light(", "gledopto_light(", 1)
    raise Unsupported(f"MUTATED m.light {sorted(diff)}")


@extend("m.light")
def _light(args):
    return [light_args(first_arg(args), False)]


@extend("tuya.tuyaLight")
def _tuya_light(args):
    return [light_args(first_arg(args), True)]
