"""Writes devices/tuya/<model>.rhai from tuya_defs.json (dump.js). Anything it does not know
raises Unsupported, and the definition is left for a hand port. compare.py verifies the output.

    python3 emit.py MODEL...                   # these definitions
    python3 emit.py --batch KIND [dp]          # every definition of a kind (switch, light, cover,
                                               # climate, lock, fan, sensor/other); dp: datapoint ones

Prints {"ok": [models written], "skipped": [[model, reason]]}. TUYA_DEFS names the dump
(default ./tuya_defs.json), TUYA_OUT the directory written (default devices/tuya; a scratch directory
for a dry run). Needs NODE_PATH (hc-setup.sh) for the expose presets.
"""
import json, os, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from expose import expose  # noqa: E402
import inline  # noqa: E402
import hand_locals  # noqa: E402
import exposes_fn  # noqa: E402

ROOT = os.path.abspath(os.path.join(HERE, *[".."] * 5))
DEFS = os.environ.get("TUYA_DEFS", "tuya_defs.json")


class Unsupported(Exception):
    pass


def supported_value_converters():
    """The names `ValueConverter::named` knows (devices/src/vendors/tuya/value_converters.rs)."""
    src = open(os.path.join(ROOT, "devices/src/vendors/tuya/value_converters.rs")).read()
    body = src[src.index("pub fn named(name: &str)"):]
    body = body[:body.index("\n    }\n")]
    return set(re.findall(r'^\s+((?:"[A-Za-z0-9_]+"\s*\|?\s*)+)=>', body, re.M) and
               re.findall(r'"([A-Za-z0-9_]+)"', "".join(re.findall(r'^\s+((?:"[A-Za-z0-9_]+"\s*\|?\s*)+)=>', body, re.M))))


VALUE_CONVERTERS = supported_value_converters() | set(re.findall(
    r'^\s+"([A-Za-z0-9_]+)" =>', open(os.path.join(ROOT, "devices/src/vendors/tuya/value_lookups.rs")).read(), re.M))


def dp_value(v):
    """A lookup value: bool, number, string or tuya::enum_(n)."""
    if isinstance(v, dict) and "tuya_enum" in v:
        return f"tuya::enum_({v['tuya_enum']})"
    if isinstance(v, (bool, int, float)):
        return json.dumps(v)
    if isinstance(v, str):
        return q(v)
    raise Unsupported(f"lookup value {v}")


def js_lookup_table(src):
    """A JS lookup literal `{ OPEN: tuya.enum(0), "6-1": 2, on: true }` -> a Rhai map."""
    body = src.strip()
    if not (body.startswith("{") and body.endswith("}")):
        raise Unsupported(f"lookup function table {body[:40]}")
    parts = []
    for entry in (e.strip() for e in body[1:-1].split(",")):
        if not entry:
            continue
        m = re.fullmatch(r'(?:"([^"]+)"|(\w+)): (.+)', entry)
        if not m:
            raise Unsupported(f"lookup function entry {entry[:40]}")
        key, value = m.group(1) or m.group(2), m.group(3).strip()
        e = re.fullmatch(r"tuya\.enum\((\d+)\)", value)
        if e:
            value = f"tuya::enum_({e.group(1)})"
        elif not re.fullmatch(r"-?\d+(\.\d+)?|true|false|\"[^\"]*\"", value):
            raise Unsupported(f"lookup function value {value[:40]}")
        parts.append(f"{q(key)}: {value}")
    return "#{ " + ", ".join(parts) + " }"


def lookup_function(fn, fallback):
    """`basic.lookup((options, device) => ..)`: `options.invert_cover ? {a} : {b}`, or
    `if (device.manufacturerName === "x" || ..) { return {a}; } return {b};` -> a lookup with
    `when` cases."""
    src = re.sub(r"//[^\n]*", "", fn)
    src = re.sub(r"\s+", " ", src).strip()
    tail = "" if fallback is None else f", fallback: {json.dumps(fallback)}"
    m = re.fullmatch(r"\(?(\w+)\)? => \1\.(\w+) \? (\{[^{}]*\}) : (\{[^{}]*\})", src)
    if m:
        a, b = js_lookup_table(m.group(3)), js_lookup_table(m.group(4))
        return f"#{{ lookup: {b}, when: [#{{ option: {q(m.group(2))}, lookup: {a} }}]{tail} }}"
    m = re.fullmatch(r"\(\w+, (\w+)\) => \{ if \(([^{}]*)\) \{ return (\{[^{}]*\}); \} return (\{[^{}]*\}); \}", src)
    if m:
        names = []
        for term in m.group(2).split(" || "):
            t = re.fullmatch(m.group(1) + r'\.manufacturerName === "([^"]+)"', term.strip())
            if not t:
                raise Unsupported(f"lookup function condition {term[:50]}")
            names.append(t.group(1))
        a, b = js_lookup_table(m.group(3)), js_lookup_table(m.group(4))
        when = f"#{{ device: #{{ manufacturer_name: {json.dumps(names)} }}, lookup: {a} }}"
        return f"#{{ lookup: {b}, when: [{when}]{tail} }}"
    raise Unsupported("value converter basic.lookup function")


def value_converter(c):
    if c is None:
        return "()"
    if not isinstance(c, dict):
        raise Unsupported(f"value converter {c!r}")
    if "vc" in c:
        if c["vc"] not in VALUE_CONVERTERS:
            raise Unsupported(f"value converter {c['vc']}")
        return q(c["vc"])
    if isinstance(c, dict) and "vc_call" in c:
        name, args = c["vc_call"], c["args"]
        if name == "basic.lookup" and 1 <= len(args) <= 2 and isinstance(args[0], dict) and "fn" not in args[0]:
            # keys quoted: lookup names may be Rhai keywords (default, static, ...)
            table = "#{ " + ", ".join(f"{q(k)}: {dp_value(v)}" for k, v in args[0].items()) + " }"
            if len(args) == 1:
                return f"#{{ lookup: {table} }}"
            if not isinstance(args[1], (str, bool, int, float)):
                raise Unsupported(f"value converter basic.lookup fallback {args[1]!r}")
            return f"#{{ lookup: {table}, fallback: {json.dumps(args[1])} }}"
        if name == "basic.lookup" and 1 <= len(args) <= 2 and isinstance(args[0], dict) and "fn" in args[0]:
            fallback = args[1] if len(args) == 2 else None
            if fallback is not None and not isinstance(fallback, (str, bool, int, float)):
                raise Unsupported(f"value converter basic.lookup fallback {fallback!r}")
            return lookup_function(args[0]["fn"], fallback)
        if name == "thermostatSystemModeAndPresetMap" and len(args) == 1 and set(args[0]) <= {"fromMap", "toMap"}:
            keys = {"deviceMode": "running_mode", "systemMode": "system_mode", "preset": "preset"}
            def state(s):
                if not isinstance(s, dict) or set(s) - set(keys) or not all(isinstance(v, str) for v in s.values()):
                    raise Unsupported(f"value converter thermostatSystemModeAndPresetMap {s!r}")
                return "#{ " + ", ".join(f"{keys[k]}: {q(v)}" for k, v in s.items()) + " }"
            from_map = ", ".join(f"{q(k)}: {state(v)}" for k, v in args[0].get("fromMap", {}).items())
            to_map = ", ".join(f"{q(k)}: {dp_value(v)}" for k, v in args[0].get("toMap", {}).items())
            return f"#{{ mode_map: #{{ from: #{{ {from_map} }}, to: #{{ {to_map} }} }} }}"
        if name == "basic.divideByWithLimits" and len(args) == 3:
            return f"#{{ divide_by_with_limits: {json.dumps(args)} }}"
        if name == "basic.raw" and not args:
            return q("raw")
        if name == "basic.divideBy" and len(args) == 1:
            return f"#{{ divide_by: {json.dumps(args[0])} }}"
        if name == "basic.scale" and len(args) == 4:
            return f"#{{ scale: {json.dumps(args)} }}"
        if name == "basic.multiplyBy" and len(args) == 1:
            return f"#{{ multiply_by: {json.dumps(args[0])} }}"
        if name == "basic.trueFalse" and len(args) == 1:
            n = args[0]["tuya_enum"] if isinstance(args[0], dict) and "tuya_enum" in args[0] else args[0]
            return f"#{{ true_false: {json.dumps(n)} }}"
        if name == "thermostatScheduleDayMultiDPWithTransitionCount" and len(args) <= 1:
            return f"#{{ schedule_day: 0, transitions: {args[0] if args else 4} }}"
        if name == "thermostatScheduleDayMultiDPWithDayNumber" and 1 <= len(args) <= 2:
            n = args[1] if len(args) > 1 else 4
            return f"#{{ schedule_day: {args[0]}, transitions: {n} }}"
        if name == "thermostatSystemModeAndPreset" and len(args) == 1 and args[0] in ("preset", "system_mode", None):
            return f"#{{ system_mode_and_preset: {q(args[0] or 'system_mode')} }}"
        if name == "tv02Preset" and not args:
            return "#{ tv02_preset: true }"
        if name == "static" and len(args) == 1:
            return f"#{{ static_value: {rhai_map(args[0])} }}"
        if name == "phaseVariant2WithPhase" and len(args) == 1:
            return f"#{{ phase_variant2_with_phase: {q(args[0])} }}"
        raise Unsupported(f"value converter {name}")
    # inline converters recognised by their source
    srcs = {side: c[side]["fn"] for side in ("from", "to") if isinstance(c.get(side), dict) and "fn" in c[side]}
    hex_from = "for (let i = 0; i < v.length; i += 4)" in srcs.get("from", "") and "TextDecoder(\"utf-8\")" in srcs.get("from", "")
    hex_to = "TextEncoder().encode(" in srcs.get("to", "") and "padStart(4, \"0\")" in srcs.get("to", "")
    if hex_from and hex_to and set(c) == {"from", "to"}:
        m = re.match(r"\(v, meta, len = (\d+)\)", srcs["to"])
        return f"#{{ hex_utf8: {m.group(1) if m else 'true'} }}"
    # zemismart button names: TextDecoder / TextEncoder, or fromCharCode / charCodeAt pairs
    limit = re.search(r"\.slice\(0, (\d+)\)", srcs.get("to", ""))
    if set(c) == {"from", "to"} and set(srcs) == {"from", "to"} and limit:
        if "TextDecoder(\"utf-8\")" in srcs["from"] and "new TextEncoder()" in srcs["to"]:
            return f"#{{ utf8_bytes: {limit.group(1)} }}"
        if "String.fromCharCode(code)" in srcs["from"] and "charCodeAt(0)" in srcs["to"]:
            return f"#{{ char_codes: {limit.group(1)} }}"
    # a keyless `from` publishing another converter's value under a key
    keyed = re.fullmatch(r"\(v, meta, options, publish\) => \{ return \{ (\w+): tuya\.valueConverter\.(\w+)"
                         r"\.from\(v, meta, options, publish\), \}; \}", inline.normalize(srcs.get("from", "")))
    if set(c) == {"from"} and keyed and keyed.group(2) in VALUE_CONVERTERS:
        return f"#{{ from: {q(keyed.group(2))}, result_key: {q(keyed.group(1))} }}"
    if srcs and set(c) <= {"from", "to"} and set(srcs) == set(c):
        sides = {side: inline_side(side, srcs[side]) or inline.side(srcs[side]) for side in srcs}
        if all(sides.values()):
            return "#{ " + ", ".join(f"{side}: {v}" for side, v in sides.items()) + " }"
    raise Unsupported("value converter function")


def inline_side(side, src):
    """A single expression inline `from` / `to` that is one side of a converter: `(v) => v`
    (raw), `(v) => v / n` (from of divideBy) or `(v) => v * n` (to of divideBy)."""
    m = re.fullmatch(r"\(?(\w+)\)? => (?:\{\s*return (.*?);?\s*\}|(.*?))", src.strip(), re.S)
    if not m:
        return None
    arg, body = m.group(1), (m.group(2) or m.group(3)).strip()
    if body == arg:
        return q("raw")
    op = "/" if side == "from" else "*"
    n = re.fullmatch(rf"{re.escape(arg)} {re.escape(op)} (\d+(?:\.\d+)?)", body)
    return f"#{{ divide_by: {n.group(1)} }}" if n else None


def tuya_datapoints(table, send_command=None):
    rows = []
    for e in table:
        dp, key = e[0], e[1]
        parts = [str(dp), "()" if key is None else q(key)]
        if len(e) > 2:
            parts.append(value_converter(e[2]))
        if len(e) > 3 and e[3]:
            o, opts = e[3], []
            if set(o) - {"optimistic", "skip"}:
                raise Unsupported(f"datapoint options {sorted(o)}")
            if "optimistic" in o:
                opts.append(f"optimistic: {json.dumps(o['optimistic'])}")
            if "skip" in o:
                if not (isinstance(o["skip"], dict) and "skip" in o["skip"]):
                    raise Unsupported("datapoint skip function")
                opts.append(f"skip: {q(o['skip']['skip'])}")
            parts.append("#{ " + ", ".join(opts) + " }")
        rows.append("[" + ", ".join(parts) + "]")
    options = f", #{{ send_command: {q(send_command)} }}" if send_command else ""
    return "tuya::datapoints([\n            " + ",\n            ".join(rows) + ",\n        ]" + options + ")"


def q(s):
    """A Rhai string literal (control characters as \\u escapes: Rhai has no \\f / \\b)."""
    out = ['"']
    for c in str(s):
        if c in '"\\':
            out.append("\\" + c)
        elif c == "\n":
            out.append("\\n")
        elif c == "\t":
            out.append("\\t")
        elif c == "\r":
            out.append("\\r")
        elif ord(c) < 0x20:
            out.append(f"\\u{ord(c):04x}")
        else:
            out.append(c)
    out.append('"')
    return "".join(out)


# --- converters ---------------------------------------------------------------------------------
FZ = {**{f"fz.{k}": f"fz::{k}()" for k in (
          "command_on", "command_off", "command_off_with_effect", "command_recall", "command_store",
          "command_move_to_level", "command_step", "command_move", "command_stop", "command_move_to_color_temp",
          "command_move_color_temperature", "command_step_color_temperature",
          "command_enhanced_move_to_hue_and_saturation", "command_move_to_hue_and_saturation", "command_step_hue",
          "command_step_saturation", "command_color_loop_set", "command_move_to_color", "command_move_hue",
          "command_move_to_saturation", "command_move_to_hue", "command_stop_move_step",
          "occupancy", "occupancy_with_timeout", "identify", "ias_smoke_alarm_1",
          "ias_occupancy_alarm_1_with_timeout", "ias_no_alarm", "ias_siren", "ias_gas_alarm_2",
          "ias_occupancy_alarm_2", "ias_occupancy_only_alarm_2", "ias_sos_alarm_2", "ias_alarm_only_alarm_1",
          "ias_carbon_monoxide_alarm_1_gas_alarm_2", "ias_enroll", "ias_vibration_alarm_1_with_timeout",
          "ias_ace_occupancy_with_timeout")},
      "fz.temperature": "fz::temperature()", "fz.humidity": "fz::humidity()", "fz.pressure": "fz::pressure()",
      "fz.battery": "fz::battery({BATTERY_META})", "fz.device_temperature": "fz::device_temperature()",
      "fz.command_toggle": "fz::command_toggle()", "fz.linkquality_from_basic": "fz::linkquality_from_basic()",
      **{f"fz.ias_{k}_alarm_1": f"fz::ias_{k}_alarm_1()" for k in (
          "occupancy", "contact", "water_leak", "gas", "carbon_monoxide", "vibration")},
      **{f"fz.ias_{k}_alarm_1_report": f"fz::ias_{k}_alarm_1_report()" for k in (
          "occupancy", "contact", "water_leak", "gas", "carbon_monoxide", "vibration")},
      **{f"fz.ignore_{k}": None for k in (
          "occupancy_report", "humidity_report", "illuminance_report", "pressure_report", "power_report",
          "light_brightness_report", "light_color_colortemp_report", "electrical_measurement", "metering",
          "basic_report", "temperature_report", "onoff_report", "genOta", "time_read", "tuya_set_time",
          "zclversion_read", "poll_ctrl", "iaszone_attreport", "iaszone_report", "iaszone_statuschange",
          "genIdentify", "genLevelCtrl_report", "command_on", "command_off", "command_step", "command_stop",
          "multistate_report", "db_report", "thermostat_report", "tuya_raw", "haDiagnostic", "zigbee_ota",
          "ota_report")},
      "fz.on_off": "fz::on_off()", "fz.electrical_measurement": "fz::electrical_measurement()",
      "fz.metering": "fz::metering()", "fz.ignore_basic_report": None, "fz.ignore_temperature_report": None,
      **{f"fz.{k}": f"fz::{k}()" for k in (
          "co2", "soil_moisture", "occupancy_timeout", "hw_version", "command_on_state", "command_off_state",
          "curtain_position_analog_output", "on_off_force_multiendpoint", "ewelink_action",
          "cover_position_via_brightness", "fan_speed", "command_arm", "command_arm_with_transaction",
          "command_emergency", "command_panic", "cover_state_via_onoff", "command_cover_open", "command_cover_close",
          "command_cover_stop", "lock", "lock_operation_event", "lock_programming_event",
          "lock_set_pin_code_response", "lock_pin_code_response", "lock_user_status_response",
          # a responder (an extend of converters only, allowed in from_zigbee)
          "lock_programming_event_read_pincode")},

      "tuya.fz.power_outage_memory": "tuya::fz_power_outage_memory()",
      "tuya.fz.cover_options": "tuya::fz_cover_options()", "tuya.fz.cover_options_2": "tuya::fz_cover_options_2()",
      "tuya.fz.backlight_mode_off_on": "tuya::fz_backlight_mode_off_on()",
      "tuya.fz.switch_type_curtain": "tuya::fz_switch_type_curtain()",
      "legacy.fz.tuya_switch": "tuya::fz_legacy_switch()", "legacy.fz.moes_switch": "tuya::fz_moes_switch()",
      # an extend: the converter and the timer publishing `running: false`
      "legacy.fz.tuya_cover": "tuya::fz_legacy_cover()",
      "legacy.fz.tuya_water_leak": "tuya::fz_water_leak()", "legacy.fz.TS0222": "tuya::fz_ts0222()",
      "legacy.fz.tuya_air_quality": "tuya::fz_air_quality()",
      "legacy.fz.tuya_dinrail_switch": "tuya::fz_dinrail_switch()",
      "fz.cover_position_tilt": "fz::cover_position_tilt({COVER_META})",
      "fz.thermostat": "fz::thermostat({THERMOSTAT_META})",
      "fz.thermostat_weekly_schedule": "fz::thermostat_weekly_schedule()",
      "fz.hvac_user_interface": "fz::hvac_user_interface()", "fz.fan": "fz::fan()",
      "tuya.fz.TS110E": "tuya::fz_ts110e()", "tuya.fz.TS110E_light_type": "tuya::fz_ts110e_light_type()",
      "tuya.fz.TS110E_switch_type": "tuya::fz_ts110e_switch_type()",
      "tuya.fz.led_controller": "tuya::fz_led_controller()", "fz.brightness": "fz::brightness()",
      "fz.color_colortemp": "fz::color_colortemp()",
      "tuya.fz.switch_type": "tuya::fz_switch_type()", "tuya.fz.on_off_action": "tuya::fz_on_off_action()",
      "fz.command_status_change_notification_action": "fz::command_status_change_notification_action()",
      "tuya.fz.power_on_behavior_1": "tuya::fz_power_on_behavior_1()",
      "tuya.fz.power_on_behavior_2": "tuya::fz_power_on_behavior_2()",
      "tuya.fz.indicator_mode": "tuya::fz_indicator_mode()",
      "tuya.fz.relay_din_led_indicator": "tuya::fz_relay_din_led_indicator()",
      "fz.on_off_skip_duplicate_transaction": "fz::on_off_skip_duplicate_transaction()",
      "fz.power_on_behavior": "fz::power_on_behavior()",
      "fz.level_config": "fz::level_config()",
      "fz.lighting_ballast_configuration": "fz::lighting_ballast_configuration()",
      **{f"legrand.fzLegrand.{k}": f"legrand::fz_{k}()" for k in (
          "cluster_fc01", "binary_input_on_off", "binary_input_moving", "scenes", "master_switch_center",
          "power_alarm", "pilot_wire_mode")},
      # meta.battery is the map of the Lumi converters
      "lumi.fromZigbee.lumi_specific": "lumi::fz_specific({BATTERY_META})",
      "lumi.fromZigbee.lumi_basic": "lumi::fz_basic({BATTERY_META})",
      "lumi.fromZigbee.lumi_curtain_position": "lumi::fz_curtain_position()",
      "lumi.fromZigbee.lumi_curtain_position_tilt": "lumi::fz_curtain_position_tilt()",
      "lumi.fromZigbee.lumi_curtain_status": "lumi::fz_curtain_status()",
      "lumi.fromZigbee.lumi_curtain_options": "lumi::fz_curtain_options()",
      # a responder (an extend of converters only, allowed in from_zigbee)
      "legrand.fzLegrand.stop_poll_on_checkin": "legrand::stop_poll_on_checkin()"}
TZ = {**{f"tz.{k}": f"tz::{k}()" for k in ("identify", "squawk", "TYZB01_on_off", "thermostat_ac_louver_position",
                                               "cover_via_brightness", "fan_speed", "arm_mode", "lock",
                                               "pincode_lock", "lock_userstatus", "lock_auto_relock_time",
                                               "lock_sound_volume")},
      # herdsman's generic tz.factory_reset (prepareDefinition) comes first and takes `reset`
      "tz.factory_reset": None,
      "tz.on_off": "tz::on_off()", "tz.battery_percentage_remaining": "tz::battery_percentage_remaining()", "tuya.tz.power_on_behavior_1": "tuya::tz_power_on_behavior_1()",
      "tuya.tz.switch_type": "tuya::tz_switch_type()",
      "tuya.tz.power_on_behavior_2": "tuya::tz_power_on_behavior_2()",
      "tuya.tz.do_not_disturb": "tuya::tz_do_not_disturb()",
      "tz.cover_state": "tz::cover_state()", "tz.cover_position_tilt": "tz::cover_position_tilt({COVER_META})",
      "tz.cover_mode": "tz::cover_mode()",
      **{f"tz.thermostat_{k}": f"tz::thermostat_{k}()" for k in (
          "local_temperature", "local_temperature_calibration", "system_mode", "running_state", "pi_heating_demand",
          "control_sequence_of_operation", "occupied_heating_setpoint", "unoccupied_heating_setpoint",
          "occupied_cooling_setpoint", "unoccupied_cooling_setpoint", "running_mode", "outdoor_temperature",
          "occupancy", "keypad_lockout", "temperature_display_mode", "temperature_setpoint_hold",
          "temperature_setpoint_hold_duration", "remote_sensing", "programming_operation_mode",
          "setpoint_raise_lower", "relay_status_log", "weekly_schedule", "clear_weekly_schedule",
          "min_heat_setpoint_limit", "max_heat_setpoint_limit", "min_cool_setpoint_limit",
          "max_cool_setpoint_limit")},
      "tz.fan_mode": "tz::fan_mode()",
      "tuya.tz.cover_calibration": "tuya::tz_cover_calibration()", "tuya.tz.cover_reversal": "tuya::tz_cover_reversal()",
      "tuya.tz.moes_cover_calibration": "tuya::tz_moes_cover_calibration()",
      "tuya.tz.switch_type_curtain": "tuya::tz_switch_type_curtain()",
      "legacy.tz.tuya_switch_state": "tuya::tz_legacy_switch_state()", "legacy.tz.moes_switch": "tuya::tz_moes_switch()",
      "legacy.tz.tuya_cover_control": "tuya::tz_legacy_cover_control()",
      "legacy.tz.tuya_cover_options": "tuya::tz_legacy_cover_options()",
      "tuya.tz.TS110E_onoff_brightness": "tuya::tz_ts110e_onoff_brightness()",
      "tuya.tz.TS110E_options": "tuya::tz_ts110e_options()",
      "tuya.tz.TS110E_light_onoff_brightness": "tuya::tz_ts110e_light_onoff_brightness()",
      "tz.light_brightness_move": "tz::light_brightness_move()",
      # herdsman's legacy light converters; {LIGHT_ARGS}: the definition's light meta as options
      **{f"tz.{k}": f"tz::{k}({{LIGHT_ARGS}})" for k in (
          "light_onoff_brightness", "light_brightness_step", "light_color", "light_colortemp",
          "light_color_colortemp")},
      **{f"tz.{k}": f"tz::{k}()" for k in (
          "light_colortemp_move", "light_colortemp_step", "light_colortemp_startup",
          "light_hue_saturation_move", "light_hue_saturation_step", "light_color_mode",
          "light_color_options", "effect")},
      "tuya.tz.led_controller": "tuya::tz_led_controller()", "tuya.tz.led_control": "tuya::tz_led_control()",
      "tz.ignore_transition": "tz::ignore(\"transition\")", "tz.ignore_rate": "tz::ignore(\"rate\")",
      "tuya.tz.backlight_indicator_mode_1": "tuya::tz_backlight_indicator_mode_1()",
      "tuya.tz.backlight_indicator_mode_2": "tuya::tz_backlight_indicator_mode_2()",
      "tuya.tz.relay_din_led_indicator": "tuya::tz_relay_din_led_indicator()",
      "tz.power_on_behavior": "tz::power_on_behavior()",
      "tz.electrical_measurement_power": "tz::electrical_measurement_power()",
      "tz.metering_power": "tz::metering_power()", "tz.currentsummdelivered": "tz::currentsummdelivered()",
      "tz.warning": "tz::warning()",
      "tz.level_config": "tz::level_config()",
      "lumi.toZigbee.lumi_motion_sensitivity": "lumi::tz_motion_sensitivity()",
      "lumi.toZigbee.lumi_curtain_position_state": "lumi::tz_curtain_position_state()",
      "lumi.toZigbee.lumi_curtain_options": "lumi::tz_curtain_options()",
      "lumi.toZigbee.lumi_curtain_hand_open": "lumi::tz_curtain_hand_open()",
      "lumi.toZigbee.lumi_curtain_reverse": "lumi::tz_curtain_reverse()",
      "lumi.toZigbee.lumi_curtain_limits_calibration_ZNCLDJ14LM": "lumi::tz_curtain_limits_calibration_zncldj14lm()", "tz.ballast_config": "tz::ballast_config()",
      "sunricher.tz.setModel": "sunricher::tz_set_model()",
      **{f"legrand.tzLegrand.{k}": f"legrand::tz_{k}()" for k in (
          "led_mode", "identify", "legrand_device_mode", "auto_mode", "pilot_wire_mode", "power_alarm")}}


# local converters of devices/tuya.ts, recognised by their source; `local::` ones are in the base
# module devices/tuya/base/local.rhai (the script gets `import "local";`)
LOCAL = [("scene_${msg.endpoint.ID}", "fz::", "local::fz_ts0726_action()"),
         # heiman.ts fzLocal.heimanClusterSpecialfz / heiman_scenes (devices/heiman/base/local.rhai)
         ("const smokeSirenLookup = {", "fz::", "local::fz_heiman_cluster_special()"),
         ('commandCinema: "cinema"', "fz::", "local::fz_heiman_scenes()"),
         # yale.ts fzLocal.ymc_action / solis_action / lia_action, YAYRD256HA2619's alarms
         # (devices/yale/base/local.rhai)
         ("action_source_user: msg.data[5]", "fz::", "local::fz_ymc_action()"),
         ('4: "indeterminate"', "fz::", "local::fz_solis_action()"),
         ("exercising all 4 unlock methods", "fz::", "local::fz_lia_action()"),
         ('9: { action: "error_jammed", state: "UNLOCK"', "fz::", "local::fz_yayrd256_alarm()"),
         # easyaccess.ts EasyCode903G2.1: actions from raw closuresDoorLock frames, `auto_relock`
         ('14: "zigbee_unlock",', "fz::",
          '#{ cluster: "closuresDoorLock", types: ["raw"], convert: |msg, meta| { '
          'let b = msg.data.raw; let names = #{ "13": "lock", "14": "zigbee_unlock", "3": "rfid_unlock", "0": "keypad_unlock" }; '
          'let at = |i| if i < b.len() { names.get(`${b[i]}`) } else { () }; '
          'let v = at.call(4); if v == "lock" || v == "zigbee_unlock" { return #{ action: v }; } '
          'let v = at.call(3); if v == () { #{} } else { #{ action: v } } } }'),
         ("{ autoRelockTime: value ? 1 : 0 }", "tz::",
          '#{ key: ["auto_relock"], convert_set: |key, value, meta| #{ actions: [zcl::write("closuresDoorLock", '
          '"autoRelockTime", "uint32", if js_truthy(value) { 1 } else { 0 })], state: #{ auto_relock: value } } }'),
         # TS0201, WSD500A, IH-K009: no 200 % battery reports below 3 V
         ("zigbee-herdsman-converters/pull/8246", "fz::", "local::fz_ts0201_battery()"),
         # ZM-35H-Q, IH012-RT01 / RT02: PIR sensitivity and keep time
         ("const keeptimelookup = { 0: 30, 1: 60, 2: 120 }", "fz::", "local::fz_zm35hq_attr()"),
         ("61441: { value: utils.getFromLookup(value, { 30: 0, 60: 1, 120: 2 }), type: 0x20 }", "tz::",
          "local::tz_zm35hq_attr()"),
         # TS0026, U86KCJ-ZP: scene buttons of cluster 65029
         ('"005f0c3b" ? msg.data[0] : msg.data[msg.data.length - 1]', "fz::",
          "local::fz_scenes_recall_scene_65029()"),
         ("53280", "tz::", "local::tz_ts0726_switch_mode()"),
         # TS0504B: white turns the RGB channels off
         ("const enableWhite = (color.isRGB()", "tz::", "tuya::tz_ts0504b_color()"),
         # TS0502B: color temperature of _TZB210_ue01a0s2 from the last two bytes of raw frames
         ("raw = msg.data.readUInt16LE(msg.data.length - 2)", "fz::",
          '#{ cluster: "lightingColorCtrl", types: ["raw"], convert: |msg, meta| { '
          'if meta.device.manufacturer_name != "_TZB210_ue01a0s2" { return (); } '
          'let b = msg.data.raw; if b.len() < 2 { return (); } '
          'let raw = b[b.len() - 2] + b[b.len() - 1] * 256; if raw > 1000 { return (); } '
          '#{ color_temp: (500.0 - raw * 347.0 / 1000.0).round().to_int() } } }'),
         # devices/legrand.ts: scene buttons by group ID (067755, WNRCB46WH)
         ('65517: "button_1",\n                65516: "button_2",\n                65515: "button_3",\n'
          '                65514: "button_4",\n            };\n            const groupId = msg.data.groupid;\n'
          '            const action = groupMap[groupId] ?? `recall_group_${groupId}`;', "fz::",
          '#{ cluster: "genScenes", types: ["commandRecall"], convert: |msg, meta| { '
          'let g = msg.data.groupid; '
          'let names = #{ "65517": "button_1", "65516": "button_2", "65515": "button_3", "65514": "button_4" }; '
          'let name = names.get(`${g}`); '
          '#{ action: if name == () { `recall_group_${g}` } else { name }, action_group: g } } }'),
         # tzLocal.TS0505B_1_transitionFixesOnOffBrightness; {LIGHT_META}: the definition's light meta
         ("Workaround for issue 1: patch transition", "tz::",
          "tz::light_onoff_brightness(#{ transition_fix: true{LIGHT_META} })")]


LOCAL += hand_locals.LOCAL


def conv(name, table):
    if name.startswith("LOCAL:"):
        local = json.loads(name[6:])
        src = local.get("src", "")
        kind = "fz::" if table is FZ else "tz::"
        types = local.get("type")
        for needle, k, rhai in LOCAL:
            if needle in src and k == kind:
                # a translation shared by converters of several clusters takes theirs
                return (rhai.replace("{CLUSTER}", json.dumps(local.get("cluster")))
                        .replace("{TYPES}", json.dumps(types if isinstance(types, list) else [types])))
        raise Unsupported(f"local converter {name[6:90]}")
    if name not in table:
        raise Unsupported(f"converter {name}")
    return table[name]


# --- predicates ---------------------------------------------------------------------------------
def predicate(fn):
    """`(m) => [..].includes(m)` / `!..` / `m === ".."` -> #{ if_manufacturer / unless_manufacturer }"""
    src = re.sub(r"\s+", " ", fn)
    m = re.fullmatch(r"\(?(\w+)\)? => (!?)\[([^\]]*)\]\.includes\(\1\)", src)
    if m:
        names = re.findall(r'"([^"]+)"', m.group(3))
        key = "unless_manufacturer" if m.group(2) else "if_manufacturer"
        return f"#{{ {key}: [{', '.join(q(n) for n in names)}] }}"
    # `m === "a" || m === "b"` / `m !== "a" && m !== "b"`
    m = re.fullmatch(r'\(?(\w+)\)? => (.*)', src)
    if m:
        arg, body = m.group(1), m.group(2)
        for op, sep, key in (("===", " || ", "if_manufacturer"), ("!==", " && ", "unless_manufacturer")):
            terms = [re.fullmatch(rf'{arg} {op} "([^"]+)"', t.strip()) for t in body.split(sep)]
            if all(terms):
                return f"#{{ {key}: [{', '.join(q(t.group(1)) for t in terms)}] }}"
    raise Unsupported(f"predicate {src[:80]}")


def split_top(s, sep):
    """Splits at `sep` outside parentheses / brackets."""
    out, depth, cur, i = [], 0, "", 0
    while i < len(s):
        if s.startswith(sep, i) and depth == 0:
            out.append(cur)
            cur, i = "", i + len(sep)
            continue
        c = s[i]
        depth += c in "([" and 1 or (-1 if c in ")]" else 0)
        cur += c
        i += 1
    return out + [cur]


DEVICE_FIELDS = {"manufacturerName": "manufacturer_name", "applicationVersion": "app_version",
                 "softwareBuildID": "sw_build_id"}


def includes_clause(term):
    """`[..].includes(device.x)` / `device.x === v` -> (key, values)"""
    m = re.fullmatch(r'device\??\.(manufacturerName|applicationVersion|softwareBuildID) === ("(?:[^"\\]|\\.)*"|\d+)', term.strip())
    if m:
        return DEVICE_FIELDS[m.group(1)], [json.loads(m.group(2))]
    m = re.fullmatch(r"\[([^\]]*)\]\.includes\(device\.(manufacturerName|applicationVersion|softwareBuildID)\)", term.strip())
    if not m:
        raise Unsupported(f"device predicate term {term[:60]}")
    key = {"manufacturerName": "manufacturer_name", "applicationVersion": "app_version",
           "softwareBuildID": "sw_build_id"}[m.group(2)]
    return key, [json.loads(x) for x in re.findall(r'"(?:[^"\\]|\\.)*"|\d+', m.group(1))]


def device_condition(fn):
    """`(device) => [..].includes(device.x) && .. || ..` -> a device condition map"""
    src = re.sub(r"\s+", " ", fn)
    body = re.sub(r"^\(?device\)? => ", "", src).strip()
    if body.startswith("(") and body.endswith(")") and len(split_top(body, " || ")) == 1 and body.count("(") == 1:
        body = body[1:-1]
    # `device.x !== v && device.x !== w`: none of them
    terms = [re.fullmatch(r'device\??\.(manufacturerName|applicationVersion|softwareBuildID) !== ("(?:[^"\\]|\\.)*"|\d+)', t.strip())
             for t in split_top(body, " && ")]
    if all(terms) and len({t.group(1) for t in terms}) == 1:
        values = [json.loads(t.group(2)) for t in terms]
        return f"#{{ {DEVICE_FIELDS[terms[0].group(1)]}: {json.dumps(values)}, not: true }}"
    maps = []
    for term in split_top(body, " || "):
        t = term.strip()
        if t.startswith("(") and t.endswith(")"):
            t = t[1:-1]
        # `device && ..`: herdsman always passes a device
        parts = [includes_clause(p) for p in split_top(t, " && ") if p.strip() != "device"]
        fields = {}
        for k, v in parts:
            fields.setdefault(k, []).extend(v)
        entries = [f"{k}: {json.dumps(v)}" for k, v in fields.items()]
        if len(parts) > 1:
            entries.append("all: true")
        maps.append("#{ " + ", ".join(entries) + " }")
    if len(maps) == 1:
        return maps[0]
    # a plain OR of single-field terms is one map (any field matches)
    return "#{ any: [" + ", ".join(maps) + "] }"


def entity_manufacturer_condition(fn):
    """`(e) => e.getDevice().manufacturerName === "a" || ...` -> a device condition map"""
    src = re.sub(r"//[^\n]*", "", fn)
    src = re.sub(r"\s+", " ", src).strip()
    body = re.sub(r"^\(?e\)? => ", "", src)
    names = []
    for term in split_top(body, " || "):
        m = re.fullmatch(r'e\.getDevice\(\)\.manufacturerName === "([^"]+)"', term.strip())
        if not m:
            raise Unsupported(f"meta predicate term {term[:60]}")
        names.append(m.group(1))
    return "#{ manufacturer_name: " + json.dumps(names) + " }"


def entity_condition(fn):
    """A definition meta function of the entity's device -> a device condition map:
    `(entity) => !!entity.getDevice().getEndpoint(12)`, and
    `(entity) => !entity.getDevice().getEndpoint(1).inputClusters.includes(2821)`."""
    src = re.sub(r"\s+", " ", fn).strip()
    m = re.fullmatch(r"\(?(\w+)\)? => !!\1\.getDevice\(\)\.getEndpoint\((\d+)\)", src)
    if m:
        return f"#{{ endpoint: [{m.group(2)}] }}"
    m = re.fullmatch(r"\(?(\w+)\)? => (!?)\1\.getDevice\(\)\.getEndpoint\((\d+)\)\.inputClusters\.includes\((\d+)\)", src)
    if m:
        neg = "not: true, " if m.group(2) else ""
        return f"#{{ {neg}input_cluster: [[{m.group(3)}, {m.group(4)}]] }}"
    raise Unsupported(f"meta function {src[:60]}")


def rhai_map(v):
    """A JSON value as a Rhai literal (`#{ key: .. }` maps)."""
    if isinstance(v, dict):
        return "#{ " + ", ".join(f"{json.dumps(k)}: {rhai_map(x)}" for k, x in v.items()) + " }"
    if isinstance(v, list):
        return "[" + ", ".join(rhai_map(x) for x in v) + "]"
    return json.dumps(v)


def value(v):
    if isinstance(v, dict) and "fn" in v:
        return predicate(v["fn"])
    return json.dumps(v)


# --- extends ------------------------------------------------------------------------------------
ONOFF_KEYS = {"endpoints": "endpoints", "onOffCountdown": "on_off_countdown", "switchType": "switch_type",
              "indicatorMode": "indicator_mode", "backlightModeOffOn": "backlight_mode_off_on",
              "powerOnBehavior2": "power_on_behavior2", "powerOutageMemory": "power_outage_memory",
              "childLock": "child_lock", "inchingSwitch": "inching_switch",
              "backlightModeOffNormalInverted": "backlight_mode_off_normal_inverted",
              "electricalMeasurements": "electrical_measurements", "switchMode": "switch_mode",
              "indicatorModeNoneRelayPos": "indicator_mode_none_relay_pos",
              "backlightModeLowMediumHigh": "backlight_mode_low_medium_high",
              "switchTypeButton": "switch_type_button", "powerOnBehavior3": "power_on_behavior3",
              "powerOnBehavior": "power_on_behavior", "switchTypeCurtain": "switch_type_curtain"}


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
        parts.append(f"{ONOFF_KEYS[k]}: {value(v)}")
    if "electricalMeasurementsFzConverter" in a:
        parts = [p if not p.startswith("electrical_measurements:") else 'electrical_measurements: "ts011f"' for p in parts]
    return "tuya::on_off(#{ " + ", ".join(parts) + " })" if parts else "tuya::on_off(#{})"


def tuya_base(args):
    a = args[0] if args else {}
    keys = {"bindBasicOnConfigure": "bind_basic_on_configure", "forceTimeUpdates": "force_time_updates",
            "queryOnConfigure": "query_on_configure", "timeStart": "time_start",
            "queryOnDeviceAnnounce": "query_on_device_announce", "queryIntervalSeconds": "query_interval_seconds"}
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


def endpoints_list(eps):
    return "[" + ", ".join(f"[{q(k)}, {v}]" for k, v in eps.items()) + "]"


# --- generic modern extends: herdsman argument -> (Rhai key, value kind) ---------------------
def zone_status_reporting(v):
    """`zoneStatusReporting: true | {min, max, change}`"""
    if isinstance(v, bool):
        return json.dumps(v)
    if isinstance(v, dict) and set(v) <= {"min", "max", "change"}:
        return "#{ " + ", ".join(f"{k}: {json.dumps(x)}" for k, x in v.items()) + " }"
    raise Unsupported(f"m.iasZoneAlarm zoneStatusReporting {v}")


def reporting_value(v):
    # `reporting: null` overrides the default and is falsy like false (`if (reporting)`)
    if v is False or v is None:
        return "false"
    # `{...config, attribute}`: an `attribute` in the config is overridden by the extend's
    if isinstance(v, dict):
        v = {k: x for k, x in v.items() if k != "attribute"}
    if isinstance(v, dict) and set(v) <= {"min", "max", "change"}:
        # `change: null` is kept: herdsman sends and records it as null
        return "#{ " + ", ".join(f"{k}: {'()' if x is None else json.dumps(x)}" for k, x in v.items()) + " }"
    raise Unsupported(f"reporting {v}")


def attribute_value(v):
    if isinstance(v, str):
        return q(v)
    if isinstance(v, dict) and set(v) <= {"ID", "type"} and "ID" in v:
        return f"#{{ id: {v['ID']}" + (f", type: {v['type']}" if "type" in v else "") + " }"
    raise Unsupported(f"attribute {v}")


def lookup_value(v):
    if not isinstance(v, dict) or any(not isinstance(x, (int, float, bool)) for x in v.values()):
        raise Unsupported("lookup values")
    return "[" + ", ".join(f"[{q(k)}, {json.dumps(x)}]" for k, x in v.items()) + "]"


def manufacturer_value(v):
    if not isinstance(v, dict) or set(v) != {"manufacturerCode"}:
        raise Unsupported(f"zigbeeCommandOptions {v}")
    return str(v["manufacturerCode"])


def access_value(v):
    if not isinstance(v, str):
        raise Unsupported(f"access {v}")
    return q(v)


def voltage_curve(v):
    if isinstance(v, dict) and set(v) == {"min", "max"}:
        return f"#{{ min: {v['min']}, max: {v['max']} }}"
    if v in ("3V_1500_2800", "3V_2100"):
        return q(v)
    raise Unsupported(f"voltageToPercentage {v}")


PLAIN = json.dumps
ATTRIBUTE_ARGS = {"name": ("name", q), "cluster": ("cluster", lambda v: q(str(v)) if isinstance(v, str) else str(v)),
                  "attribute": ("attribute", attribute_value), "description": ("description", q),
                  "access": ("access", access_value), "entityCategory": ("entity_category", q),
                  "label": ("label", q), "zigbeeCommandOptions": ("manufacturer_code", manufacturer_value),
                  "reporting": ("reporting", reporting_value), "endpointName": ("endpoint_name", q),
                  "endpointNames": ("endpoint_names", PLAIN), "homeassistant": ("homeassistant", lambda v: rhai_map(v))}
def validate_value(v):
    """`validate: (value) => {..}` of `m.text`: its hand translation in inline.py."""
    rhai = inline.validate(v.get("fn", "")) if isinstance(v, dict) else None
    if rhai is None:
        raise Unsupported("m.text validate")
    return rhai


def manufacturer_zone_attributes(v):
    keys = {"name": "name", "bit": "bit", "valueOn": "value_on", "valueOff": "value_off",
            "description": "description", "entityCategory": "entity_category"}
    if not isinstance(v, list) or any(not isinstance(a, dict) or set(a) - set(keys) for a in v):
        raise Unsupported(f"iasZoneAlarm manufacturerZoneAttributes {str(v)[:60]}")
    return "[" + ", ".join("#{ " + ", ".join(f"{keys[k]}: {json.dumps(x)}" for k, x in a.items()) + " }" for a in v) + "]"


def illuminance_scale(v):
    """`scale: (v) => v` (the attribute is lux already) → `scale: "raw"`; another function →
    its closure from `inline.py`."""
    if isinstance(v, dict) and re.fullmatch(r"\((\w+)\)\s*=>\s*\1", v.get("fn", "").strip()):
        return q("raw")
    if isinstance(v, dict) and inline.scale(v.get("fn", "")):
        return inline.scale(v["fn"])
    raise Unsupported(f"m.illuminance scale {str(v)[:60]}")


def numeric_scale(v):
    """A number as it is; a function of a read-only numeric → its closure from inline.py."""
    if isinstance(v, dict):
        if "fn" in v and inline.scale(v["fn"]):
            return inline.scale(v["fn"])
        raise Unsupported(f"m.numeric scale {str(v)[:60]}")
    return PLAIN(v)


EXTEND_ARGS = {
    "m.numeric": ("numeric", {**ATTRIBUTE_ARGS, "valueMin": ("value_min", PLAIN), "valueMax": ("value_max", PLAIN),
                              "valueStep": ("value_step", PLAIN), "unit": ("unit", q), "scale": ("scale", numeric_scale),
                              "precision": ("precision", PLAIN)}),
    "m.binary": ("binary", {**ATTRIBUTE_ARGS, "valueOn": ("value_on", PLAIN), "valueOff": ("value_off", PLAIN)}),
    "m.enumLookup": ("enum_lookup", {**ATTRIBUTE_ARGS, "lookup": ("lookup", lookup_value)}),
    "m.text": ("text", {**ATTRIBUTE_ARGS, "validate": ("validate", validate_value)}),
    "m.thermostatUi": ("thermostat_ui", {"endpointNames": ("endpoint_names", PLAIN), "reporting": ("reporting", PLAIN)}),
    "m.battery": ("battery", {"voltage": ("voltage", PLAIN), "percentage": ("percentage", PLAIN),
                              "lowStatus": ("low_status", PLAIN), "percentageReporting": ("percentage_reporting", PLAIN),
                              "voltageReporting": ("voltage_reporting", PLAIN),
                              "dontDividePercentage": ("dont_divide_percentage", PLAIN),
                              "percentageReportingConfig": ("percentage_reporting_config", reporting_value),
                              "voltageReportingConfig": ("voltage_reporting_config", reporting_value),
                              "lowStatusReportingConfig": ("low_status_reporting_config", reporting_value),
                              "voltageToPercentage": ("voltage_to_percentage", voltage_curve)}),
    "m.temperature": ("temperature", {"reporting": ("reporting", reporting_value), "valueMin": ("value_min", PLAIN),
                                      "valueMax": ("value_max", PLAIN)}),
    "m.humidity": ("humidity", {"reporting": ("reporting", reporting_value), "valueMin": ("value_min", PLAIN),
                                "valueMax": ("value_max", PLAIN)}),
    "m.pressure": ("pressure", {"reporting": ("reporting", reporting_value)}),
    "m.illuminance": ("illuminance", {"reporting": ("reporting", reporting_value), "access": ("access", access_value),
                                      "endpointNames": ("endpoint_names", PLAIN), "scale": ("scale", illuminance_scale)}),
    "m.iasZoneAlarm": ("ias_zone_alarm", {"zoneType": ("zone_type", q), "zoneAttributes": ("zone_attributes", PLAIN),
                                          "zoneStatusReporting": ("zone_status_reporting", zone_status_reporting),
                                          "description": ("description", q), "invertAlarm": ("invert_alarm", PLAIN),
                                          "alarmTimeout": ("alarm_timeout", PLAIN),
                                          "endpointId": ("endpoint_id", lambda v: json.dumps(v) if isinstance(v, int) else (_ for _ in ()).throw(Unsupported(f"iasZoneAlarm endpointId {v!r}"))),
                                          "manufacturerZoneAttributes": ("manufacturer_zone_attributes", manufacturer_zone_attributes)}),
    "m.commandsOnOff": ("commands_on_off", {"commands": ("commands", PLAIN), "bind": ("bind", PLAIN),
                                            "endpointNames": ("endpoint_names", PLAIN)}),
    "m.commandsLevelCtrl": ("commands_level_ctrl", {"commands": ("commands", PLAIN), "bind": ("bind", PLAIN),
                                                    "endpointNames": ("endpoint_names", PLAIN)}),
    "m.commandsColorCtrl": ("commands_color_ctrl", {"commands": ("commands", PLAIN), "bind": ("bind", PLAIN),
                                                    "endpointNames": ("endpoint_names", PLAIN)}),
    "m.commandsWindowCovering": ("commands_window_covering", {"commands": ("commands", PLAIN), "bind": ("bind", PLAIN),
                                                              "endpointNames": ("endpoint_names", PLAIN)}),
    "m.commandsScenes": ("commands_scenes", {"commands": ("commands", PLAIN), "bind": ("bind", PLAIN),
                                             "endpointNames": ("endpoint_names", PLAIN)}),
    "m.quirkAddEndpointCluster": ("quirk_add_endpoint_cluster", {
        "endpointID": ("endpoint_id", PLAIN), "inputClusters": ("input_clusters", PLAIN),
        "outputClusters": ("output_clusters", PLAIN)}),
    "m.pollControl": ("poll_control", {"longPollInterval": ("long_poll_interval", PLAIN),
                                       "checkinInterval": ("checkin_interval", PLAIN),
                                       "endpointId": ("endpoint_id", PLAIN)}),
    "m.occupancy": ("occupancy", {"endpointNames": ("endpoint_names", PLAIN), "reporting": ("reporting", PLAIN),
                                  "reportingConfig": ("reporting_config", reporting_value),
                                  "pirConfig": ("pir_config", PLAIN)}),
    "m.bindCluster": ("bind_cluster", {"cluster": ("cluster", q), "clusterType": ("cluster_type", q),
                                       "endpointNames": ("endpoint_names", PLAIN)}),
    "m.actionEnumLookup": ("action_enum_lookup", {"cluster": ("cluster", q), "attribute": ("attribute", attribute_value),
                                                  "actionLookup": ("action_lookup", lookup_value),
                                                  "endpointNames": ("endpoint_names", PLAIN),
                                                  "buttonLookup": ("button_lookup", lookup_value),
                                                  "extraActions": ("extra_actions", PLAIN),
                                                  "commands": ("commands", PLAIN)}),
}


# modernExtend presets that are `numeric({defaults, ...args})`: expanded when the dedicated
# native extend doesn't take the arguments.
_MINUTE_HOUR = {"min": "10_SECONDS", "max": "1_HOUR"}
NUMERIC_PRESETS = {
    "m.co2": {"name": "co2", "cluster": "msCO2", "label": "CO2", "attribute": "measuredValue",
              "reporting": {**_MINUTE_HOUR, "change": 0.00005}, "description": "Measured value", "unit": "ppm",
              "scale": 0.000001, "access": "STATE_GET"},
    "m.soilMoisture": {"name": "soil_moisture", "cluster": "msSoilMoisture", "attribute": "measuredValue",
                       "reporting": {**_MINUTE_HOUR, "change": 100}, "description": "Measured soil moisture value",
                       "unit": "%", "scale": 100, "access": "STATE_GET"},
    "m.deviceTemperature": {"name": "device_temperature", "cluster": "genDeviceTempCfg",
                            "attribute": "currentTemperature", "reporting": False,
                            "description": "Temperature of the device", "unit": "°C", "access": "STATE_GET",
                            "entityCategory": "diagnostic"},
    "m.temperature": {"name": "temperature", "cluster": "msTemperatureMeasurement", "attribute": "measuredValue",
                      "reporting": {**_MINUTE_HOUR, "change": 100}, "description": "Measured temperature value",
                      "unit": "°C", "scale": 100, "access": "STATE_GET"},
    "m.pressure": {"name": "pressure", "cluster": "msPressureMeasurement", "attribute": "measuredValue",
                   "reporting": {**_MINUTE_HOUR, "change": 5}, "description": "The measured atmospheric pressure",
                   "unit": "hPa", "scale": 1, "access": "STATE_GET"},
    "m.pm25": {"name": "pm25", "cluster": "pm25Measurement", "attribute": "measuredValue",
               "reporting": {**_MINUTE_HOUR, "change": 1}, "description": "Measured PM2.5 (particulate matter) concentration",
               "unit": "µg/m³", "access": "STATE_GET"},
    "m.humidity": {"name": "humidity", "cluster": "msRelativeHumidity", "attribute": "measuredValue",
                   "reporting": {**_MINUTE_HOUR, "change": 100}, "description": "Measured relative humidity",
                   "unit": "%", "scale": 100, "access": "STATE_GET"},
}


def meter_part(v, keys=("change", "divisor", "multiplier", "min", "max")):
    if isinstance(v, bool):
        return json.dumps(v)
    if isinstance(v, dict) and set(v) <= set(keys):
        return "#{ " + ", ".join(f"{k}: {json.dumps(x)}" for k, x in v.items()) + " }"
    raise Unsupported(f"electricityMeter value {v}")


def meter_power(v):
    """`power: {cluster: "metering" | "electrical", ...}`"""
    if isinstance(v, dict) and v.get("cluster") not in (None, "metering", "electrical"):
        raise Unsupported(f"electricityMeter power cluster {v['cluster']}")
    return meter_part(v, ("change", "divisor", "multiplier", "min", "max", "cluster"))


def _fz_source(v):
    return re.sub(r"\s+", " ", (v.get("convert") or {}).get("fn", "")) if isinstance(v, dict) else ""


def _normalized_js(src):
    """JavaScript without comments, whitespace and the module prefixes TypeScript adds
    (`(0, utils_1.f)` / `utils.f` -> `f`), to tell copies of a converter apart from changes."""
    src = re.sub(r"//[^\n]*", "", src)
    src = re.sub(r"\(0, \w+\.(\w+)\)", r"\1", src)
    src = re.sub(r"\butils(?:_1)?\.", "", src)
    return re.sub(r"\s+", "", src)


def _herdsman_fz_convert(name):
    """The `convert` source of herdsman's `fz.<name>` (dist/converters/fromZigbee.js)."""
    pkg = os.path.join(os.environ.get("NODE_PATH", ""), "zigbee-herdsman-converters")
    src = open(os.path.join(pkg, "dist/converters/fromZigbee.js")).read()
    m = re.search(r"^exports\." + name + r" = \{\n(.*?)^\};", src, re.S | re.M)
    if not m or "convert: " not in m.group(1):
        sys.exit(f"emit.py: fz.{name} not found in fromZigbee.js")
    body = m.group(1)[m.group(1).index("convert: ") + len("convert: "):]
    return body[:body.rindex("}") + 1]


def copy_of_fz(v, name):
    """Whether `v` (a dumped converter) is herdsman's `fz.<name>` copied verbatim."""
    # the source as dumped, with its line breaks (`//` comments end at them)
    src = (v.get("convert") or {}).get("fn", "") if isinstance(v, dict) else ""
    return bool(src) and _normalized_js(src) == _normalized_js(_herdsman_fz_convert(name))


# the `fzMetering` / `fzElectricalMeasurement` local to a herdsman file, recognised by their source
# (herdsman file, needle, function of devices/<vendor>/base/local.rhai): the meter extend gets
# `false` (no converter) and the script the local one in `from_zigbee`
METER_LOCAL = [
    ("bituo_technik.js", 'getClusterAttributeValue("haElectricalMeasurement", "acPowerDivisor") || 1',
     "local::fz_electrical_measurement()"),
    ("develco.js", 'const divisor = 1000; // msg.endpoint.getClusterAttributeValue("seMetering", "divisor")',
     "local::fz_metering_emizb132()"),
    ("develco.js", "Divisor for current depends on interface_mode", "local::fz_electrical_measurement_emizb132()"),
    ("datek.js", "Filter incorrect 0 energy values reported by the device", "local::fz_metering_datek()"),
    ("salus_controls.js", 'meta.device.dateCode === "20160120"', "local::fz_sp600_power()"),
]
LOCAL_FZ = []  # the local converters of the definition being emitted (METER_LOCAL)


def meter_local(v):
    """`false` and the local converter for the script's `from_zigbee`, when `v` is one of
    METER_LOCAL's."""
    src = (v.get("convert") or {}).get("fn", "") if isinstance(v, dict) else ""
    for file, needle, rhai in METER_LOCAL:
        if CURRENT.get("file") == file and needle in src:
            LOCAL_FZ.append(rhai)
            return "false"
    return None


def meter_fz_metering(v):
    """`fzMetering`: develco.fz.metering (fz.metering unless currentSummDelivered is 0); a copy
    of fz.metering is the default."""
    src = _fz_source(v)
    if "msg.data.currentSummDelivered !== 0" in src and "fz.metering.convert" in src:
        return "develco::fz_metering()"
    if copy_of_fz(v, "metering"):
        return None
    local = meter_local(v)
    if local:
        return local
    raise Unsupported("m.electricityMeter fzMetering")


def meter_fz_default_electrical(v):
    """`fzElectricalMeasurement`: develco.fz.electrical_measurement guards fz.electrical_measurement
    with `!Number.isNaN(..)` of decoded integers, which always holds: the default converter."""
    src = _fz_source(v)
    if "Number.isNaN(msg.data.rmsVoltage)" in src and "fz.electrical_measurement.convert" in src:
        return None
    if copy_of_fz(v, "electrical_measurement"):
        return None
    local = meter_local(v)
    if local:
        return local
    raise Unsupported("m.electricityMeter fzElectricalMeasurement")


EXTEND_ARGS["m.electricityMeter"] = ("electricity_meter", {
    "fzMetering": ("fz_metering", meter_fz_metering),
    "fzElectricalMeasurement": ("fz_electrical_measurement", meter_fz_default_electrical),
    "cluster": ("cluster", lambda v: q(v) if v in ("electrical", "both", "metering") else (_ for _ in ()).throw(Unsupported(f"electricityMeter cluster {v}"))),
    "power": ("power", meter_power),
    **{k: (k, meter_part) for k in ("voltage", "current", "energy")},
    "acFrequency": ("ac_frequency", meter_part), "producedEnergy": ("produced_energy", meter_part),
    "powerFactor": ("power_factor", meter_part), "apparentPower": ("apparent_power", meter_part),
    "threePhase": ("three_phase", PLAIN),
    "electricalMeasurementType": ("electrical_measurement_type",
                                  lambda v: q(v) if v in ("ac", "dc", "both") else (_ for _ in ()).throw(Unsupported(f"electricityMeter type {v}"))),
    "type": (None, lambda v: None if v == "electricity" else (_ for _ in ()).throw(Unsupported(f"electricityMeter type {v}"))),
    "configureReporting": ("configure_reporting", PLAIN), "endpointNames": ("endpoint_names", PLAIN),
    "tariffs": ("tariffs", PLAIN), "status": ("status", PLAIN), "extendedStatus": ("extended_status", PLAIN)})
# m.gasMeter(): genericMeter with type gas (gas_meter applies gasMeter's defaults)
EXTEND_ARGS["m.gasMeter"] = ("gas_meter", {k: v for k, v in EXTEND_ARGS["m.electricityMeter"][1].items()
                                           if k not in ("fzMetering", "fzElectricalMeasurement", "type")})


THERMOSTAT_PARTS = {"localTemperature": "local_temperature", "localTemperatureCalibration": "local_temperature_calibration",
                    "setpoints": "setpoints", "systemMode": "system_mode", "runningState": "running_state", "runningMode": "running_mode",
                    "piHeatingDemand": "pi_heating_demand", "ctrlSeqeOfOper": "ctrl_seqe_of_oper"}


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
        keys = {"values": ("values", rhai_map), "configure": ("configure", configure),
                "toZigbee": ("to_zigbee", skip), "fromZigbee": ("from_zigbee", skip)}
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
        if k == "zigbeeCommandOptions" and v == {}:  # no options: the same as leaving it out
            continue
        if key is None:  # a value that is the default: validated, then left out
            conv(v)
            continue
        # {manufacturerCode, disableDefaultResponse} (lib/lumi.ts manufacturerOptions.lumi)
        if k == "zigbeeCommandOptions" and isinstance(v, dict) and v.get("disableDefaultResponse") is True:
            v = {x: y for x, y in v.items() if x != "disableDefaultResponse"}
            parts.append("disable_default_response: true")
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
        code = a.get("manufacturerCode")
        extra = f", manufacturer_code: {code}" if code is not None else ""
        attrs.append(f"{q(key)}: #{{ id: {a['ID']}, type: {a['type']}{extra} }}")
    # the cluster's own code: the default of reads, writes and commands without one
    options = []
    code = c.get("manufacturerCode")
    if code is not None:
        options.append(f"manufacturer_code: {code}")
    for key, rhai_key in (("commands", "commands"), ("commandsResponse", "commands_response")):
        if c.get(key):
            options.append(f"{rhai_key}: {custom_commands(c[key])}")
    options = f", #{{ {', '.join(options)} }}" if options else ""
    return f"custom_cluster({q(name)}, {c['ID']}, #{{ {', '.join(attrs)} }}{options})"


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


def m_enum_lookup(args):
    a = args[0]
    parts = [f"name: {q(a['name'])}",
             "lookup: [" + ", ".join(f"[{q(k)}, {v}]" for k, v in a["lookup"].items()) + "]",
             f"cluster: {q(a['cluster'])}"]
    at = a["attribute"]
    parts.append(f"attribute: #{{ id: {at['ID']}, type: {at['type']} }}" if isinstance(at, dict) else f"attribute: {q(at)}")
    parts.append(f"description: {q(a['description'])}")
    for k, v in a.items():
        if k in ("name", "lookup", "cluster", "attribute", "description"):
            continue
        if k == "zigbeeCommandOptions" and set(v) == {"manufacturerCode"}:
            parts.append(f"manufacturer_code: {v['manufacturerCode']}")
        elif k == "endpointName":
            parts.append(f"endpoint_name: {q(v)}")
        elif k == "entityCategory":
            parts.append(f"entity_category: {q(v)}")
        elif k == "access":
            parts.append(f"access: access::{v}")
        else:
            raise Unsupported(f"m.enumLookup {k}")
    return "enum_lookup(#{ " + ", ".join(parts) + " })"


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
            parts.append("level_config: #{" + (f" features: {json.dumps(v['features'])} " if "features" in v else "") + "}")
        elif k == "levelReportingConfig":
            parts.append(f"level_reporting_config: {reporting_value(v)}")
        elif k == "minBrightness" and tuya:
            parts.append(f"min_brightness: {json.dumps(v)}")
        elif isinstance(v, dict) and "condition" in v:
            snake = re.sub(r"([A-Z0-9])", lambda m: "_" + m.group(1).lower(), k)
            parts.append(f"{snake}: {v['condition']}")
        elif k in ("effect", "configureReporting", "moveToLevelWithOnOffDisable", "doNotDisturb", "colorPowerOnBehavior",
                   "turnsOffAtBrightness1", "noOffTransitionWhenOff", "powerOnBehavior") or (k == "switchType" and tuya):
            # turnsOffAtBrightness1 -> turns_off_at_brightness1 (no underscore before the digit)
            snake = re.sub(r"([A-Z])", lambda m: "_" + m.group(1).lower(), k)
            parts.append(f"{snake}: {json.dumps(v)}")
        else:
            raise Unsupported(f"{'tuyaLight' if tuya else 'm.light'} {k}")
    fn = "tuya::light" if tuya else "light"
    return f"{fn}(#{{ {', '.join(parts)} }})" if parts else f"{fn}()"


# lib/philips.ts philips2Cluster (addManuSpecificPhilips2Cluster)
PHILIPS2_CLUSTER = 'custom_cluster("manuSpecificPhilips2", 64515, #{ "state": #{ id: 2, type: 65 } }, #{ manufacturer_code: 4107 })'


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
    if diff.get("onEvent_changed") and diff.get("ota") and all("willUnfreeze" in x for x in added) \
            and set(diff) <= {"toZigbee_added", "toZigbee_removed", "ota", "onEvent_changed", "exposes_changed"}:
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
    if removed and set(removed) <= gledopto and len(added) == len(removed) and all("* 3.3" in a or "gledopto_light_color" in a for a in added):
        return base.replace("light(", "gledopto_light(", 1)
    raise Unsupported(f"MUTATED m.light {sorted(diff)}")


def yale_lock_extend(args):
    """yale.ts `lockExtend(meta, lockStateOptions, binds)` -> `local::lock_extend(..)`
    (devices/yale/base/local.rhai)."""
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


# vendor extends without arguments -> their native / inline equivalent
VENDOR_EXTENDS = {
    "sunricher.externalSwitchType": "sunricher::external_switch_type()",
    "sunricher.minimumPWM": "sunricher::minimum_pwm()",
    "sunricher.motorControl": "sunricher::motor_control()",
    "lumi.lumiZigbeeOTA": "lumi::zigbee_ota()",
    "ikea.ikeaBattery": "ikea::battery()",
    "ikea.ikeaConfigureGenPollCtrl": "ikea::configure_gen_poll_ctrl()",
    "ikea.ikeaConfigureRemote": "ikea::configure_remote()",
    "ikea.smartPlugLedEnable": "ikea::smart_plug_led_enable()",
    # devices/pushok_hardware/base/local.rhai
    "pushok.pushokExtend.pulseCounter": "local::pulse_counter()",
    "pushok.pushokExtend.extendedTemperature": "local::extended_temperature()",
    # devices/ikea/base/local.rhai
    "ikea.addIkeaGenScenesCluster": "local::gen_scenes_cluster()",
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
    "develco.addCustomClusterManuSpecificDevelcoGenBasic": "develco::gen_basic_cluster()",
    "develco.addCustomClusterManuSpecificDevelcoIasZone": "develco::ias_zone_cluster()",
    "develco.addCustomClusterManuSpecificDevelcoAirQuality": "develco::air_quality_cluster()",
    "develco.addCustomDevelcoSeMeteringCluster": "develco::se_metering_cluster()",
    "develco.readGenBasicPrimaryVersions": "develco::read_gen_basic_primary_versions()",
    "develco.faultStatus": "develco::fault_status()",
    "develco.batteryLowAA": "develco::battery_low_aa()",
    "develco.airQuality": "develco::air_quality()",
    # heiman.ts heimanExtend members (devices/heiman/base/local.rhai)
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
    "heiman.heimanExtend.heimanClusterSensorWifiExposure": "local::sensor_wifi_exposure()",
    "heiman.heimanExtend.heimanClusterSensorActiveTrigger": "local::sensor_active_trigger()",
    "heiman.heimanExtend.heimanClusterSensorTestTrigger": "local::sensor_test_trigger()",
    # lib/adurosmart.ts onOffReporting(): configure only
    "adurosmart.onOffReporting": 'extend(#{ configure: [zcl::bind("genOnOff", #{ endpoint: 1 }), '
                                 'zcl::report("genOnOff", "onOff", 0, 300, 1, #{ endpoint: 1 })] })',
}

DEVELCO_PRESETS = {
    "develco.temperature": ("m.temperature", {}),
    "develco.deviceTemperature": ("m.deviceTemperature", {"reporting": {"min": "5_MINUTES", "max": "1_HOUR", "change": 2}}),
    "develco.currentSummation": ("m.numeric", {
        "name": "current_summation", "cluster": "seMetering", "attribute": "develcoCurrentSummation",
        "description": "Current summation value sent to the display. e.g. 570 = 0,570 kWh",
        "access": "SET", "valueMin": 0, "valueMax": 268435455}),
    "develco.pulseConfiguration": ("m.numeric", {
        "name": "pulse_configuration", "cluster": "seMetering", "attribute": "develcoPulseConfiguration",
        "description": "Pulses per kwh. Default 1000 imp/kWh. Range 0 to 65535",
        "access": "ALL", "valueMin": 0, "valueMax": 65535}),
}



def manufacturer_code(name):
    """zigbee-herdsman's `Zcl.ManufacturerCode.<name>` as its number."""
    path = os.path.join(os.environ["NODE_PATH"], "zigbee-herdsman/dist/zspec/zcl/definition/manufacturerCode.js")
    m = re.search(r'ManufacturerCode\["%s"\] = (\d+)' % re.escape(name), open(path).read())
    if not m:
        raise Unsupported(f"manufacturer code {name}")
    return m.group(1)

def extend(e):
    """An extend's translation; a vendor wrapper this doesn't know falls back to the m.* call it
    returned unchanged (dump.js `inner`: lumi.lumiCurtainSpeed -> m.numeric({...}))."""
    try:
        return known_extend(e)
    except Unsupported:
        inner = e.get("inner")
        if not inner or not inner["name"].startswith("m."):
            raise
        return known_extend(inner)


def fz_convert_extend(e):
    """`m.numeric({.., fzConvert})` & co: the extend without its converter, then a local one with
    the translated function (`inline.py`), as herdsman's `convert: fzConvert ?? ..`."""
    n, (a, *rest) = e["name"], e["args"]
    convert = inline.fz_convert(a["fzConvert"].get("fn", ""))
    cluster = a.get("cluster") or NUMERIC_PRESETS.get(n, {}).get("cluster")
    if convert is None or not cluster:
        raise Unsupported(f"{n} fzConvert")
    out = known_extend({**e, "args": [{k: v for k, v in a.items() if k != "fzConvert"}, *rest]})
    local = (f"#{{ cluster: {q(cluster)}, types: [\"attributeReport\", \"readResponse\"], "
             f"convert: {convert} }}")
    return [f"without_from_zigbee({out[0]})", *out[1:], f"extend(#{{ from_zigbee: [{local}] }})"]


def known_extend(e):
    if e["name"] == "MUTATED m.light":
        return [wrapped_light(e)]
    if e["name"] == "MUTATED m.onOff" and CURRENT.get("file") == "philips.js" \
            and set(e.get("diff", {})) == {"configure_changed", "onEvent_changed", "ota"}:
        # philips.m.onOff: m.onOff({ota: true, ...args}) with addManuSpecificPhilips2Cluster
        return [m_on_off(e.get("args") or []), PHILIPS2_CLUSTER]
    if e["name"] == "MUTATED m.windowCovering" and CURRENT.get("file") == "somfy.js" \
            and e.get("args") == [{"controls": ["lift"]}] \
            and "getGlydeaState" in json.dumps(e.get("diff", {})):
        # glydeaWindowCovering: its converters drop the motor's spurious position 0 (native)
        return ["somfy::glydea_window_covering()"]
    if e["name"] == "MUTATED m.thermostat" and CURRENT.get("file") == "elko.js" \
            and set(e.get("diff", {})) == {"fromZigbee_added", "toZigbee_added", "exposes_changed"} \
            and "elkoPowerStatus" in json.dumps(e["diff"]):
        # elkoExtend.elkoThermostat: ELKO's climate features, power and converters (base module)
        return [m_thermostat(e["args"]).replace("thermostat(", "local::elko_thermostat(", 1)]
    if e["name"] == "MUTATED m.onOff" and CURRENT.get("file") == "gledopto.js" \
            and set(e.get("diff", {})) == {"onEvent_changed"}:
        # gledoptoOnOff: its onEvent is a 5 s poll of genOnOff onOff
        return ["local::" + m_on_off(e.get("args") or []).replace("on_off(", "on_off_with_poll(", 1)]
    if "args" not in e or e["name"].startswith("MUTATED"):
        raise Unsupported(f"extend {e['name']}")
    n, args = e["name"], e["args"]
    if args and isinstance(args[0], dict) and isinstance(args[0].get("fzConvert"), dict):
        return fz_convert_extend(e)
    # lib/develco.ts: m.* / m.numeric with Develco's defaults, overridden by the arguments
    if n in DEVELCO_PRESETS and len(args) <= 1 and all(isinstance(a, dict) for a in args):
        n, defaults = DEVELCO_PRESETS[n]
        args = [{**defaults, **(args[0] if args else {})}]
    if n in EXTEND_ARGS:
        try:
            return [generic_extend(n, args)]
        except Unsupported:
            if n not in NUMERIC_PRESETS:
                raise
    if n in NUMERIC_PRESETS:
        if len(args) > 1 or (args and not isinstance(args[0], dict)):
            raise Unsupported(f"{n} arguments")
        return [generic_extend("m.numeric", [{**NUMERIC_PRESETS[n], **(args[0] if args else {})}])]
    if n == "m.deviceAddCustomCluster":
        return [custom_cluster(args)]
    if n == "m.iasWarning":
        a = args[0] if args else {}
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
        return [f"ias_warning(#{{ {', '.join(parts)} }})" if parts else "ias_warning()"]
    if n in VENDOR_EXTENDS and not args:
        return [VENDOR_EXTENDS[n]]
    if n == "lumi.lumiReadPositionOnReport" and args in (["genAnalogOutput"], ["genMultistateOutput"], ["genBasic"]):
        return [f"lumi::read_position_on_report({q(args[0])})"]
    if n == "develco.customPulseTrigger" and len(args) <= 1 and set(args[0] if args else {}) <= {"endpointNames"}:
        names = (args[0] if args else {}).get("endpointNames")
        return [f"develco::custom_pulse_trigger(#{{ endpoint_names: {json.dumps(names)} }})" if names is not None
                else "develco::custom_pulse_trigger()"]
    if n == "ikea.ikeaDotsClick" and len(args) == 1 and set(args[0]) <= {"endpointNames", "dotsPrefix"}:
        a = args[0]
        prefix = ", dots_prefix: true" if a.get("dotsPrefix") else ""
        return [f"ikea::dots_click(#{{ endpoint_names: {json.dumps(a.get('endpointNames', []))}{prefix} }})"]
    # adurosmart.dimmerRemote() / sceneRemote(): remote(actionLookup), its cluster first
    if n in ("adurosmart.dimmerRemote", "adurosmart.sceneRemote") and not args:
        return ["local::remote_key_cluster()", f"local::{'dimmer' if 'dimmer' in n else 'scene'}_remote()"]
    # adurosmart.electricityMeter(): m.electricityMeter with fixed arguments (lib/adurosmart.ts)
    if n == "adurosmart.electricityMeter" and not args:
        return [generic_extend("m.electricityMeter", [{
            "cluster": "electrical", "energy": False,
            "power": {"multiplier": 1, "divisor": 10, "min": 0, "max": 300, "change": 0.1},
            "current": {"multiplier": 1, "divisor": 1000, "min": 0, "max": 300, "change": 0.01},
            "voltage": {"multiplier": 1, "divisor": 100, "min": 0, "max": 300, "change": 0.01}}])]
    if n == "m.linkQuality":
        a = args[0] if args else {}
        if set(a) - {"reporting", "attribute", "reportingConfig"}:
            raise Unsupported(f"m.linkQuality {sorted(a)}")
        parts = []
        if a.get("reporting"):
            parts.append("reporting: true")
            if "attribute" in a:
                parts.append(f"attribute: {q(a['attribute'])}")
            if "reportingConfig" in a:
                parts.append(f"reporting_config: {reporting_value(a['reportingConfig'])}")
        return ["link_quality(#{ " + ", ".join(parts) + " })" if parts else "link_quality()"]
    # m.forceDeviceType({type}): the definition key `device_type`
    if n == "m.forceDeviceType" and len(args) == 1 and set(args[0]) == {"type"}:
        return [f"__DEVICE_TYPE__{args[0]['type']}"]
    if n == "m.quirkCheckinInterval" and len(args) == 1:
        return [f"quirk_checkin_interval({json.dumps(args[0])})"]
    if n == "tuya.tuyaBase":
        return [tuya_base(args)]
    if n == "tuya.tuyaOnOff":
        return [tuya_on_off(args)]
    if n == "m.thermostat":
        return [m_thermostat(args)]
    if n == "m.reconfigureReportingsOnDeviceAnnounce" and not args:
        return ["reconfigure_reportings_on_device_announce()"]
    if n == "m.skipDefaultResponse" and not args:
        return ["skip_default_response()"]
    if n == "m.iasArmCommandDefaultResponse" and not args:
        return ["ias_arm_command_default_response()"]
    if n == "m.iasGetPanelStatusResponse":
        if not args:
            return ["ias_get_panel_status_response()"]
        if len(args) == 1 and set(args[0]) <= {"audiblenotif"}:
            return [f"ias_get_panel_status_response(#{{ audiblenotif: {json.dumps(args[0]['audiblenotif'])} }})"]
    if n == "tuya.tuyaLedIndicator" and not args:
        return ["tuya::led_indicator()"]
    # an empty converter: herdsman only skips its "no converter" log
    if n == "m.ignoreClusterReport" and len(args) == 1 and set(args[0]) == {"cluster"}:
        return []
    if n == "tuya.tuyaCoverSwitchType" and not args:
        return ["tuya::cover_switch_type()"]
    if n == "m.lock":
        a = args[0]
        keys = {"endpointNames": "endpoint_names", "pinCodeCount": "pin_code_count",
                "readPinCodeOnProgrammingEvent": "read_pin_code_on_programming_event"}
        if set(a) - set(keys):
            raise Unsupported(f"m.lock {sorted(set(a) - set(keys))}")
        return ["lock(#{ " + ", ".join(f"{keys[k]}: {json.dumps(v)}" for k, v in a.items()) + " })"]
    if n == "yale.lockExtend":
        return [yale_lock_extend(args)]
    if n == "m.windowCovering":
        a = args[0]
        keys = {"controls": "controls", "stateSource": "state_source", "configureReporting": "configure_reporting",
                "coverInverted": "cover_inverted", "coverMode": "cover_mode", "endpointNames": "endpoint_names"}
        if set(a) - set(keys):
            raise Unsupported(f"m.windowCovering {sorted(set(a) - set(keys))}")
        return ["window_covering(#{ " + ", ".join(f"{keys[k]}: {json.dumps(v)}" for k, v in a.items()) + " })"]
    if n == "m.deviceAddCustomCluster" and args[0] == "closuresWindowCovering":
        tuya_attrs = {"tuyaMovingState": 0xf000, "tuyaCalibration": 0xf001, "tuyaMotorReversal": 0xf002,
                      "moesCalibrationTime": 0xf003, "tuyaSwitchType": 0x8000}
        attrs = args[1].get("attributes", {})
        if any(tuya_attrs.get(k) != v.get("ID") for k, v in attrs.items()) or args[1].get("commands"):
            raise Unsupported("closuresWindowCovering custom cluster")
        return ["tuya::cover_cluster()"]
    if n == "m.writeTimeDaily" and len(args) == 1 and set(args[0]) == {"endpointId"}:
        # a daily poll writing genTime `time`
        return ["__POLL__#{ interval: 86400, actions: [zcl::write_local_time(%d)] }" % args[0]["endpointId"]]
    if n == "m.poll":
        return [m_poll(args[0])]
    if n in ("tuya.tuyaLight", "m.light"):
        return [light_args(args[0] if args else {}, n == "tuya.tuyaLight")]
    if n == "m.deviceEndpoints":
        a = args[0]
        extra = ""
        if "multiEndpointSkip" in a:
            extra = f", multi_endpoint_skip: {json.dumps(a['multiEndpointSkip'])}"
        if set(a) - {"endpoints", "multiEndpointSkip"}:
            raise Unsupported("deviceEndpoints args")
        return [f"device_endpoints(#{{ endpoints: {endpoints_list(a['endpoints'])}{extra} }})"]
    if n == "m.identify":
        a = args[0] if args else {}
        if set(a) - {"isSleepy", "endpointNames"}:
            raise Unsupported("identify args")
        parts = (["is_sleepy: true"] if a.get("isSleepy") else []) + (
            [f"endpoint_names: {json.dumps(a['endpointNames'])}"] if a.get("endpointNames") else [])
        return ["identify(#{ " + ", ".join(parts) + " })" if parts else "identify()"]
    if n == "m.lightingBallast" and not args:
        return ["lighting_ballast()"]
    if n == "m.forcePowerSource":
        return [f"force_power_source({q(args[0]['powerSource'])})"]
    if n == "m.onOff":
        return [m_on_off(args)]
    if n == "tuya.electricityMeasurementPoll":
        a = args[0] if args else {}
        parts = []
        for k, key in (("electricalMeasurement", "electrical_measurement"), ("metering", "metering")):
            if k in a:
                v = a[k]
                parts.append(f"{key}: {device_condition(v['fn']) if isinstance(v, dict) else json.dumps(v)}")
        if "optionDescription" in a:
            parts.append(f"option_description: {q(a['optionDescription'])}")
        if set(a) - {"electricalMeasurement", "metering", "optionDescription"}:
            raise Unsupported("electricityMeasurementPoll args")
        return ["tuya::electricity_measurement_poll(#{ " + ", ".join(parts) + " })" if parts else "tuya::electricity_measurement_poll()"]
    if n == "tuya.tuyaMagicPacket":
        return ["tuya::magic_packet()"]
    if n == "tuya.tuyaWeatherForecast":
        a = args[0] if args else {}
        keys = {"includeCurrentWeather": "include_current_weather", "numberOfForecastDays": "number_of_forecast_days",
                "correctForNegativeValues": "correct_for_negative_values", "weatherConditionMap": "weather_condition_map"}
        if set(a) - set(keys):
            raise Unsupported(f"tuya.tuyaWeatherForecast {sorted(set(a) - set(keys))}")
        def val(k, v):
            if k == "weatherConditionMap":
                return "#{ " + ", ".join(f"{n}: {i}" for n, i in v.items()) + " }"
            return json.dumps(v)
        if not a:
            return ["tuya::weather_forecast()"]
        return ["tuya::weather_forecast(#{ " + ", ".join(f"{keys[k]}: {val(k, v)}" for k, v in a.items()) + " })"]
    raise Unsupported(f"extend {n}")


# --- configure ----------------------------------------------------------------------------------
def statement_end(s, start):
    """The index after the `;` ending the statement at `start` (unparsed: the definition is skipped)."""
    end = s.find(";", start)
    if end < 0:
        raise Unsupported(f"configure: no statement end in {re.sub(r'\s+', ' ', s[start:start + 60])!r}")
    return end + 1


with open(os.path.join(ROOT, "crates/protocol/src/zcl/herdsman_clusters.json")) as f:
    CLUSTERS = json.load(f)["clusters"]
REP_INTERVAL = {"HOUR": 3600, "MAX": 65000, "MINUTE": 60, "MINUTES_5": 300, "MINUTES_10": 600, "MINUTES_15": 900,
                "MINUTES_30": 1800, "SECONDS_10": 10, "SECONDS_5": 5}
# herdsman's data type IDs -> the names `zcl::write` takes
DATA_TYPES = {0x10: "bool", 0x18: "bitmap8", 0x19: "bitmap16", 0x1b: "bitmap32", 0x20: "uint8", 0x21: "uint16",
              0x22: "uint24", 0x23: "uint32", 0x28: "int8", 0x29: "int16", 0x2a: "int24", 0x2b: "int32",
              0x30: "enum8", 0x31: "enum16", 0x39: "single", 0x42: "char_str"}


# the custom clusters of the definition being emitted (m.deviceAddCustomCluster, possibly through a
# vendor wrapper): herdsman's cluster with the custom attributes added, `custom` naming them
CUSTOM = {}


def set_custom_clusters(d):
    CUSTOM.clear()
    for e in d["extend"]:
        e = e if e["name"] == "m.deviceAddCustomCluster" else e.get("inner") or {}
        if e.get("name") != "m.deviceAddCustomCluster":
            continue
        name, c = e["args"][0], e["args"][1]
        base = CLUSTERS.get(name, {})
        CUSTOM[name] = {**base, "attributes": {**base.get("attributes", {}), **c.get("attributes", {})},
                        "custom": set(c.get("attributes", {})), "manufacturerCode": c.get("manufacturerCode")}


def cluster_table(cluster):
    """herdsman's cluster table entry, with the definition's custom attributes."""
    return CUSTOM.get(cluster) or CLUSTERS.get(cluster)


def cluster_attribute(cluster, attr):
    """herdsman's cluster table entry of a named attribute (herdsman's clusters and the
    definition's custom ones)."""
    c = cluster_table(cluster)
    if c is None:
        raise Unsupported(f"configure: cluster {cluster} not in herdsman's table")
    a = c.get("attributes", {}).get(attr)
    if a is None:
        raise Unsupported(f"configure: attribute {cluster}.{attr}")
    return a


def reporting_helpers():
    """herdsman's lib/reporting.js helpers `payload(attr, min, max, change)` + configureReporting
    (+ a read), for the attributes our cluster table (herdsman's, `herdsman_clusters.json`)
    knows: name -> (cluster, attr, min, max, change, read)."""
    pkg = os.path.join(os.environ.get("NODE_PATH", ""), "zigbee-herdsman-converters")
    src = open(os.path.join(pkg, "dist/lib/reporting.js")).read()
    known = {name: set(c.get("attributes", {})) for name, c in CLUSTERS.items()}
    rep = REP_INTERVAL
    out = {}
    pat = (r'const (\w+) = async \(endpoint, overrides\) => \{\s*const p = payload\("(\w+)", ([^,]+), ([^,]+), ([^,]+), '
           r'overrides\);\s*await endpoint\.configureReporting\("(\w+)", p\);\s*'
           r'(?:await endpoint\.read\("\w+", \["(\w+)"\]\);\s*)?\};')
    for m in re.finditer(pat, src):
        name, attr, mn, mx, ch, cluster, read = m.groups()
        val = lambda v: rep[v.split(".")[-1]] if "repInterval" in v else ("()" if v == "null" else int(v))
        if attr in known.get(cluster, set()):
            out[name] = (cluster, attr, val(mn), val(mx), val(ch), read)
    if not out:
        # the cluster table or reporting.js changed format: fail instead of skipping every
        # definition with a reporting.* call in its configure
        sys.exit("emit.py: no reporting helpers found (cluster table / reporting.js format changed?)")
    return out


REPORTING = reporting_helpers()
MAGIC = 'zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe]))'


def js_obj(s):
    """A small JS object / array literal of numbers / strings -> dict / list (with herdsman's
    `constants.repInterval.*` and hex numbers)."""
    s = re.sub(r"constants(?:_1)?\.repInterval\.(\w+)", lambda m: str(REP_INTERVAL.get(m.group(1), m.group(0))), s.strip())
    s = re.sub(r"\b0x([0-9a-fA-F]+)\b", lambda m: str(int(m.group(1), 16)), s)
    s = re.sub(r"([{,]\s*)(\w+)\s*:", r'\1"\2":', s)
    s = re.sub(r",\s*([}\]])", r"\1", s)
    try:
        return json.loads(s)
    except json.JSONDecodeError as e:
        raise Unsupported(f"object literal {s[:60]}") from e


def configure_reporting(cluster, r, ep):
    """`zcl::report` of one `endpoint.configureReporting` record (named attributes only)."""
    keys = {"attribute", "minimumReportInterval", "maximumReportInterval", "reportableChange"}
    if not isinstance(r, dict) or set(r) != keys or not isinstance(r["attribute"], str):
        raise Unsupported(f"configure: configureReporting record {r!r}"[:110])
    cluster_attribute(cluster, r["attribute"])
    change = r["reportableChange"]
    if change is None:  # Node's Buffer writes `null` as 0
        change = 0
    if not isinstance(change, (int, float)):
        raise Unsupported(f"configure: reportableChange {change!r}")
    return (f"zcl::report({q(cluster)}, {q(r['attribute'])}, {r['minimumReportInterval']}, "
            f"{r['maximumReportInterval']}, {change}{opt(ep)})")


def request_options(src):
    """A JS literal of herdsman's request options (`{ manufacturerCode: Zcl.ManufacturerCode.X,
    sendPolicy: "immediate" }`) as a dict, the manufacturer code as its number."""
    src = re.sub(r"zigbee_herdsman_1\.Zcl\.ManufacturerCode\.(\w+)", lambda m: manufacturer_code(m.group(1)), src)
    return js_obj(src)


def zcl_options(options, kind):
    """The Rhai options (`key: value` strings) of herdsman's request options for a `read`,
    `write` or `report`. `disableDefaultResponse: true` is herdsman's default for these global
    commands, so it changes nothing; anything without a Rhai form is unsupported."""
    o = []
    for k, v in options.items():
        if k == "manufacturerCode" and isinstance(v, int) and kind != "report":
            o.append(f"manufacturer_code: {v:#06x}")
        elif k == "sendPolicy" and isinstance(v, str) and kind != "report":
            o.append(f"send_policy: {q(v)}")
        elif k == "disableRecovery" and isinstance(v, bool) and kind != "report":
            if v:
                o.append("disable_recovery: true")
        elif k == "profileId" and isinstance(v, int) and kind != "report":
            o.append(f"profile: {v:#06x}")
        elif k == "disableResponse" and isinstance(v, bool) and kind in ("write", "command"):
            o.append(f"disable_response: {str(v).lower()}")
        elif k == "disableDefaultResponse" and isinstance(v, bool) and kind == "command":
            # a cluster specific command asks for a default response unless told otherwise
            if v:
                o.append("disable_default_response: true")
        elif k == "disableDefaultResponse" and v is True:
            continue
        else:
            raise Unsupported(f"configure: {kind} option {k}")
    return o


def write_attributes(cluster, attrs, options, ep):
    """`zcl::write`s of `endpoint.write(cluster, {attr: value | {value, type}}, options)`."""
    if cluster_table(cluster) is None:
        raise Unsupported(f"configure: cluster {cluster} not in herdsman's table")
    o = zcl_options(options, "write")
    if ep is not None:
        o.append(f"endpoint: {ep}")
    opts = f", #{{ {', '.join(o)} }}" if o else ""
    lines = []
    for attr, v in attrs.items():
        if isinstance(v, dict):
            if set(v) != {"value", "type"} or not attr.isdigit():
                raise Unsupported(f"configure: write {attr}: {v!r}")
            key, dt, v = int(attr), v["type"], v["value"]
        else:
            if attr.isdigit():
                raise Unsupported(f"configure: write {attr} without a type")
            if options.get("manufacturerCode") is not None and attr not in cluster_table(cluster).get("custom", ()):
                raise Unsupported("configure: manufacturer specific write by name")
            key, dt = q(attr), cluster_attribute(cluster, attr)["type"]
        if dt not in DATA_TYPES or not isinstance(v, (int, float, bool)):
            raise Unsupported(f"configure: write {attr} type {dt} value {v!r}")
        lines.append(f"zcl::write({q(cluster)}, {key}, {q(DATA_TYPES[dt])}, {json.dumps(v)}{opts})")
    return lines


def opt(ep):
    return "" if ep is None else f", #{{ endpoint: {ep} }}"


def indent(text, n):
    """A (possibly multi-line) configure step indented for its place: lines after the first."""
    return text.replace("\n", "\n" + " " * n)


def nested(head, lists):
    """`head` + step lists + `)`: on one line while each list has at most one step and the line
    stays short, else one step per line like hand-written scripts:

        zcl::attempt([
            zcl::report(..),
            zcl::read(..),
        ], [
            zcl::save_attributes(..),
        ])
    """
    one = head + ", ".join(f"[{', '.join(l)}]" for l in lists) + ")"
    if all(len(l) <= 1 for l in lists) and len(one) <= 100 and "\n" not in one:
        return one
    parts = ["[" + "".join(f"\n    {indent(x, 4)}," for x in l) + "\n]" if l else "[]" for l in lists]
    return head + ", ".join(parts) + ")"


def m_poll(a):
    """m.poll({key, defaultIntervalSeconds, poll, option, optionKey}): the poll function's steps
    as actions; with an option, an extend with the option and the poll (interval from the option
    `optionKey`, default `<key>_poll_interval`), else a poll of the definition."""
    if set(a) - {"key", "defaultIntervalSeconds", "poll", "option", "optionKey"} \
            or not isinstance(a.get("poll"), dict):
        raise Unsupported(f"m.poll {sorted(a)}")
    src = a["poll"]["fn"].strip()
    m = re.match(r"(?:async )?\(device(?:, options)?\) => (\{.*\}|await .*|[^{].*)$", src, re.S)
    if not m:
        raise Unsupported("m.poll function")
    body = m.group(1)
    body = body[1:-1] if body.startswith("{") else body + ";"
    # `if (!ep) return;` / `if (ep == null) { return; }`: a missing endpoint fails the request
    body = re.sub(r"if \(!?\w+(?: == null)?\)\s*(?:\{\s*return;\s*\}|return;)", "", body)
    c = Configure()
    c.stmts(body, {})
    if c.device_type or not c.lines:
        raise Unsupported("m.poll body")
    if "option" not in a:
        return "__POLL__#{ interval: %d, actions: [%s] }" % (a["defaultIntervalSeconds"], ", ".join(c.lines))
    option_key = a.get("optionKey", f"{a['key']}_poll_interval")
    actions = "".join(f"\n                {x}," for x in c.lines)
    return (f"extend(#{{\n            options: [{expose(a['option']['expose'])}],\n"
            f"            poll: #{{ interval: {a['defaultIntervalSeconds']}, option: {q(option_key)}, actions: [{actions}\n"
            f"            ] }},\n        }})")


class Configure:
    def __init__(self):
        self.lines, self.device_type = [], None

    def ep(self, expr, env):
        expr = expr.strip()
        # the first endpoint, or the one with an input cluster: what a request without an
        # endpoint goes to
        if expr == "device.endpoints[0]" or re.fullmatch(
                r'device\.endpoints\.find\(\(e\) => e\.supportsInputCluster\("\w+"\)\)', expr):
            return None
        m = re.fullmatch(r"device\.getEndpoint\((\w+)\)", expr)
        if m:
            v = m.group(1)
            return int(str(env.get(v, v)), 0)
        if expr in env:
            return None if env[expr] is None else int(str(env[expr]), 0)
        raise Unsupported(f"endpoint {expr}")

    def if_chain_end(self, s):
        """The length of `if (..) {..} else if (..) {..} .. else {..}` at the start of `s`."""
        i = 0
        while True:
            depth, j = 0, i + 3
            while True:
                depth += {"(": 1, ")": -1}.get(s[j], 0)
                if depth == 0:
                    break
                j += 1
            after = s[j + 1:].lstrip()
            _, end = self.block(after, 0)
            i = len(s) - len(after) + end
            tail = s[i:].lstrip()
            if re.match(r"else if \(", tail):
                i = len(s) - len(tail) + 5
            elif re.match(r"else \{", tail):
                _, end = self.block(tail, 5)
                return len(s) - len(tail) + end
            else:
                return i

    def stmts(self, body, env, optional=False):
        i = 0
        body = re.sub(r"/\*.*?\*/", "", body, flags=re.S)
        while i < len(body):
            rest = body[i:].lstrip()
            if not rest:
                break
            i = len(body) - len(rest)
            if rest.startswith("//"):
                i = body.index("\n", i) + 1 if "\n" in body[i:] else len(body)
                continue
            m = re.match(r"for \(const (\w+) of \[([^\]]*)\]\) \{", rest)
            if m:
                inner, end = self.block(rest, m.end() - 1)
                for v in re.findall(r"\d+", m.group(2)):
                    self.stmts(inner, {**env, m.group(1): v}, optional)
                i += end
                continue
            m = re.match(r"try \{", rest)
            if m:
                # `try { ..steps } catch { ..fallback }`: the first failure skips the remaining
                # steps and runs the fallback (a catch that only logs or comments is empty)
                inner, end = self.block(rest, m.end() - 1)
                steps = Configure()
                steps.stmts(inner, env)
                after = rest[end:].lstrip()
                cm = re.match(r"catch(?: \(\w+\))? \{", after)
                if not cm:
                    raise Unsupported("try without catch")
                cinner, cend = self.block(after, cm.end() - 1)
                fallback = Configure()
                fallback.stmts(cinner, env)
                if fallback.lines:
                    self.add(nested("zcl::attempt(", [steps.lines, fallback.lines]), optional)
                elif len(steps.lines) == 1:
                    self.add(steps.lines[0], True)
                elif steps.lines:
                    self.add(nested("zcl::attempt(", [steps.lines]), optional)
                i += end + (len(rest[end:]) - len(after)) + cend
                continue
            m = re.match(r'if \(device\.powerSource === "Unknown"\) \{\s*device\.powerSource = "([^"]+)";\s*device\.save\(\);\s*\}', rest)
            if m:
                self.lines.append(f"zcl::set_power_source_when_unknown({q(m.group(1))})")
                i += m.end()
                continue
            m = re.match(r'if \((\w+)\.binds\.some\(\(b\) => b\.cluster\.name === "(\w+)"\)\) \{\s*await \1\.unbind\("\2", coordinatorEndpoint\);\s*\}', rest)
            if m:
                # herdsman's unbind checks the binding to the coordinator itself, as does the action
                self.add(f"zcl::unbind_if_bound({q(m.group(2))}{opt(self.ep(m.group(1), env))})", optional)
                i += m.end()
                continue
            m = re.match(r"if \((?!device\.getEndpoint)", rest)
            if m:
                # if (<device predicate>) { .. } else { .. }
                depth, j = 0, 3
                while True:
                    depth += {"(": 1, ")": -1}.get(rest[j], 0)
                    if depth == 0:
                        break
                    j += 1
                cond = rest[4:j]
                after = rest[j + 1:].lstrip()
                inner, end = self.block(after, 0)
                consumed = (len(rest) - len(after)) + end
                yes = Configure()
                yes.stmts(inner, dict(env), optional)
                no = Configure()
                tail = rest[consumed:].lstrip()
                em = re.match(r"else \{", tail)
                if em:
                    einner, eend = self.block(tail, em.end() - 1)
                    no.stmts(einner, dict(env), optional)
                    consumed = (len(rest) - len(tail)) + eend
                elif re.match(r"else if \(", tail):
                    # `else if (..) {..}`: the else branch is the rest of the chain
                    chain = 5 + self.if_chain_end(tail[5:])
                    no.stmts(tail[5:chain], dict(env), optional)
                    consumed = (len(rest) - len(tail)) + chain
                self.lines.append(nested(f"zcl::if_device({device_condition('(device) => ' + cond)}, ", [yes.lines, no.lines]))
                i += consumed
                continue
            m = re.match(r"if \(device\.getEndpoint\((\d+)\)\) ?", rest)
            if m:
                stmt_end = statement_end(rest, m.end())
                sub = Configure()
                sub.stmts(rest[m.end():stmt_end], env, optional)
                self.lines.append(nested(f"zcl::for_endpoints([{m.group(1)}], ", [sub.lines]))
                i += stmt_end
                continue
            end = statement_end(rest, 0)
            # object literals spanning lines
            while rest[:end].count("{") > rest[:end].count("}"):
                end = statement_end(rest, end)
            self.statement(re.sub(r"\s+", " ", rest[:end - 1]).strip(), env, optional)
            i += end

    def block(self, s, open_idx):
        depth = 0
        for j in range(open_idx, len(s)):
            if s[j] == "{":
                depth += 1
            elif s[j] == "}":
                depth -= 1
                if depth == 0:
                    return s[open_idx + 1:j], j + 1
        raise Unsupported("unbalanced block")

    def list_arg(self, arg, env):
        if arg.startswith("["):
            return js_obj(arg)
        if "@" + arg in env:
            return env["@" + arg]
        raise Unsupported(f"configure: list {arg}")

    def options(self, arg, env):
        """herdsman's request options: a literal or a `const` named before."""
        if not arg:
            return {}
        if arg.startswith("{"):
            return request_options(arg)
        if "%" + arg in env:
            return env["%" + arg]
        if arg in FILE_OPTIONS:
            return FILE_OPTIONS[arg]
        raise Unsupported(f"configure: options {arg}")

    def add(self, line, optional):
        wrap = optional and not line.startswith("zcl::optional(")
        self.lines.append(f"zcl::optional({line})" if wrap else line)

    def statement(self, s, env, optional):
        m = re.fullmatch(r'await utils\.ignoreUnsupportedAttribute\(async \(\) => (?:\{ (.+?); \}|(await [^;]+?)), "[^"]*"\)', s)
        if m:
            # only UNSUPPORTED_ATTRIBUTE is ignored in herdsman; here any failure
            return self.statement(m.group(1) or m.group(2), env, True)
        if s == "await tuya.configureMagicPacket(device, coordinatorEndpoint)":
            return self.lines.append(MAGIC)
        if s in ("device.save()", "") or s.startswith("logger_1.logger."):
            return
        m = re.fullmatch(r"await utils\.sleep\((\d+)\)", s)
        if m:
            return self.lines.append(f"zcl::wait({m.group(1)})")
        m = re.fullmatch(r"const (\w+) = (\{[^{}]*\})", s)
        if m:
            # request options used by later statements: `const options = { manufacturerCode: .. }`
            env["%" + m.group(1)] = request_options(m.group(2))
            return
        m = re.fullmatch(r"const (\w+) = device\.getEndpoint\((\w+)\)", s)
        if m:
            env[m.group(1)] = env.get(m.group(2), m.group(2))
            return
        m = re.fullmatch(r"const (\w+) = (device\.endpoints\b.*)", s)
        if m:
            env[m.group(1)] = self.ep(m.group(2), env)
            return
        # a request not awaited whose failure is only logged: `ep.read(..).catch((error) => ..)`
        m = re.fullmatch(r"(\w+)\s*(\.(?:read|write|command)\(.*\))\s*\.catch\(\(\w*\) => .*\)", s)
        if m:
            return self.statement(f"await {m.group(1)}{m.group(2)}", env, True)
        m = re.fullmatch(r'const (\w+) = reporting\.payload\("(\w+)", ([\w.]+), ([\w.]+), ([\w.]+)\)', s)
        if m:
            # herdsman `reporting.payload(attribute, min, max, change)`: a one-entry reporting list
            def num(v):
                v = v.removeprefix("constants.repInterval.")
                return REP_INTERVAL[v] if v in REP_INTERVAL else int(v, 0)
            env["@" + m.group(1)] = [{"attribute": m.group(2), "minimumReportInterval": num(m.group(3)),
                                      "maximumReportInterval": num(m.group(4)), "reportableChange": num(m.group(5))}]
            return
        m = re.fullmatch(r"const (\w+) = (\[.*\])", s)
        if m:
            # a list used by a later statement: `const binds = ["genBasic", ..]`, `const payload = [{..}]`
            env["@" + m.group(1)] = js_obj(m.group(2))
            return
        m = re.fullmatch(r"await reporting\.bind\((.+?), coordinatorEndpoint, (\[[^\]]*\]|\w+)\)", s)
        if m:
            ep = self.ep(m.group(1), env)
            for c in self.list_arg(m.group(2), env):
                if not isinstance(c, str):
                    raise Unsupported(f"configure: bind {c!r}")
                self.add(f"zcl::bind({q(c)}{opt(ep)})", optional)
            return
        m = re.fullmatch(r"await (.+?)\.unbind\(\"(\w+)\", coordinatorEndpoint\)", s)
        if m:
            # herdsman skips it without a recorded binding to the coordinator, as does the action
            ep = self.ep(m.group(1), env)
            return self.add(f"zcl::unbind_if_bound({q(m.group(2))}{opt(ep)})", optional)
        m = re.fullmatch(r"await (.+?)\.configureReporting\(\"(\w+)\", (\[.*\]|\w+)(?:, (\w+|\{[^{}]*\}))?\)", s)
        if m:
            report_options = dict(self.options(m.group(4), env)) if m.group(4) else {}
            # the custom cluster's own code, which the reporting request carries anyway
            if report_options.get("manufacturerCode") == (cluster_table(m.group(2)) or {}).get("manufacturerCode"):
                report_options.pop("manufacturerCode", None)
            if report_options and zcl_options(report_options, "report"):
                raise Unsupported("configure: configureReporting options")
            ep = self.ep(m.group(1), env)
            for r in self.list_arg(m.group(3), env):
                self.add(configure_reporting(m.group(2), r, ep), optional)
            return
        m = re.fullmatch(r"await (.+?)\.write\(\"(\w+)\", (\{.*?\})(?:, (\{[^{}]*\}|\w+))?\)", s)
        if m:
            ep = self.ep(m.group(1), env)
            for line in write_attributes(m.group(2), js_obj(m.group(3)), self.options(m.group(4), env), ep):
                self.add(line, optional)
            return
        m = re.fullmatch(r"await reporting\.(\w+)\((.+?)(?:, (\{[^}]*\}|\w+))?\)", s)
        if m and m.group(1) in REPORTING:
            cl, attr, mn, mx, ch, read = REPORTING[m.group(1)]
            # the overrides: a literal or a `const overrides = { min, max, change }` named before
            o = self.options(m.group(3), env)
            mn, mx, ch = o.get("min", mn), o.get("max", mx), o.get("change", ch)
            ep = self.ep(m.group(2), env)
            self.add(f"zcl::report({q(cl)}, {q(attr)}, {mn}, {mx}, {ch}{opt(ep)})", optional)
            if read:
                self.add(f"zcl::read({q(cl)}, [{q(read)}]{opt(ep)})", optional)
            return
        m = re.fullmatch(r"await reporting\.readEletricalMeasurementMultiplierDivisors\((\w[\w.()0-9]*?)(, true)?\)", s)
        if m:
            ep = self.ep(m.group(1), env)
            batches = [["acVoltageMultiplier", "acVoltageDivisor", "acCurrentMultiplier"],
                       ["acCurrentDivisor", "acPowerMultiplier", "acPowerDivisor"]]
            if m.group(2):
                batches.append(["acFrequencyDivisor", "acFrequencyMultiplier"])
            for b in batches:
                self.add(f"zcl::read(\"haElectricalMeasurement\", [{', '.join(q(a) for a in b)}]{opt(ep)})", optional)
            return
        m = re.fullmatch(r"await reporting\.readMeteringMultiplierDivisor\((.+?)\)", s)
        if m:
            ep = self.ep(m.group(1), env)
            return self.add(f"zcl::read(\"seMetering\", [\"multiplier\", \"divisor\"]{opt(ep)})", optional)
        m = re.fullmatch(r"(?:await )?(.+?)\.saveClusterAttributeKeyValue\(\"(\w+)\", (\{.*\})\)", s)
        if m:
            ep = self.ep(m.group(1), env)
            o = js_obj(m.group(3))
            return self.lines.append(f"zcl::save_attributes({q(m.group(2))}, #{{ {', '.join(f'{k}: {v}' for k, v in o.items())} }}, #{{ endpoint: {ep} }})")
        m = re.fullmatch(r"await (.+?)\.read\(\"(\w+)\", \[([^\]]*)\]\)", s)
        if m:
            ep = self.ep(m.group(1), env)
            attrs = ", ".join(a.strip() for a in m.group(3).split(",") if a.strip())
            return self.add(f"zcl::read({q(m.group(2))}, [{attrs}]{opt(ep)})", optional)
        # devices/lumi.ts: `{ manufacturerCode: manufacturerCode }` (lumi.manufacturerCode)
        m = re.fullmatch(r"await (.+?)\.read\(\"(\w+)\", \[([^\]]*)\], \{ manufacturerCode: manufacturerCode \}\)", s)
        if m and CURRENT.get("file") == "lumi.js":
            ep = self.ep(m.group(1), env)
            attrs = ", ".join(a.strip() for a in m.group(3).split(","))
            o = "manufacturer_code: lumi::MANUFACTURER_CODE" + (f", endpoint: {ep}" if ep is not None else "")
            return self.add(f"zcl::read({q(m.group(2))}, [{attrs}], #{{ {o} }})", optional)
        # a read with a named manufacturer code (heiman.ts: HEIMAN_TECHNOLOGY_CO_LTD)
        m = re.fullmatch(r"await (.+?)\.read\(\"(\w+)\", \[([^\]]*)\], \{ manufacturerCode: zigbee_herdsman_1\.Zcl\.ManufacturerCode\.(\w+),? \}\)", s)
        if m:
            ep = self.ep(m.group(1), env)
            attrs = ", ".join(a.strip() for a in m.group(3).split(",") if a.strip())
            o = f"manufacturer_code: {manufacturer_code(m.group(4))}" + (f", endpoint: {ep}" if ep is not None else "")
            return self.add(f"zcl::read({q(m.group(2))}, [{attrs}], #{{ {o} }})", optional)
        # a read with other request options (`const options = {..}`, `{ sendPolicy: "immediate" }`)
        m = re.fullmatch(r"await (.+?)\.read\(\"(\w+)\", \[([^\]]*)\], (\w+|\{[^{}]*\})\)", s)
        if m:
            ep = self.ep(m.group(1), env)
            attrs = ", ".join(a.strip() for a in m.group(3).split(",") if a.strip())
            o = zcl_options(self.options(m.group(4), env), "read") + ([f"endpoint: {ep}"] if ep is not None else [])
            return self.add(f"zcl::read({q(m.group(2))}, [{attrs}]{f', #{{ {(chr(44) + " ").join(o)} }}' if o else ''})", optional)
        m = re.fullmatch(r"await (.+?)\.command\(\"(\w+)\", \"(\w+)\", (\{.*?\})(?:, (\w+|\{[^{}]*\}))?\)", s)
        if m:
            if m.group(2) not in CLUSTERS:
                raise Unsupported(f"configure: cluster {m.group(2)} not in herdsman's table")
            ep = self.ep(m.group(1), env)
            o = zcl_options(self.options(m.group(5), env), "command") + ([f"endpoint: {ep}"] if ep is not None else [])
            opts = f", #{{ {', '.join(o)} }}" if o else ""
            return self.add(f"zcl::command({q(m.group(2))}, {q(m.group(3))}, {rhai_map(js_obj(m.group(4)))}{opts})", optional)
        m = re.fullmatch(r"await (.+?)\.writeLocalTime\(\"(\w+)\", \"(\w+)\", (\w+|\{[^{}]*\})\)", s)
        if m:
            ep = self.ep(m.group(1), env)
            dt = DATA_TYPES[cluster_attribute(m.group(2), m.group(3))["type"]]
            o = zcl_options(self.options(m.group(4), env), "write") + ([f"endpoint: {ep}"] if ep is not None else [])
            return self.add(f"zcl::write_local_time({q(m.group(2))}, {q(m.group(3))}, {q(dt)}, #{{ {', '.join(o)} }})", optional)
        m = re.fullmatch(r'device\.powerSource = "([^"]+)"', s)
        if m:
            return self.lines.append(f"zcl::set_power_source({q(m.group(1))})")
        m = re.fullmatch(r'device\.type = "(\w+)"', s)
        if m:
            self.device_type = m.group(1)
            return
        m = re.fullmatch(r'utils\.attachOutputCluster\(device, (.+?), "(\w+)"\)', s)
        if m:
            return self.lines.append(f"zcl::attach_output_cluster({q(m.group(2))}, #{{ endpoint: {self.ep(m.group(1), env)} }})")
        raise Unsupported(f"configure: {s[:100]}")


# request options defined at the top of a device file
FILE_OPTIONS = {"manuSinope": {"manufacturerCode": 0x119c}}  # sinope.ts

# sinope.ts: the local time since 2000 written to the display (`zcl::write_local_time`)
LOCAL_TIME = re.compile(
    r"const thermostatDate = new Date\(\);\s*const thermostatTimeSec = thermostatDate\.getTime\(\) / 1000;\s*"
    r"const thermostatTimezoneOffsetSec = thermostatDate\.getTimezoneOffset\(\) \* 60;\s*"
    r"const (\w+) = Math\.round\(thermostatTimeSec - thermostatTimezoneOffsetSec - 946684800\);\s*"
    r"await (\w+)\.write\(\"(\w+)\", \{ \1 \}(?:, (\w+))?\);")


def configure(src):
    c = Configure()
    if src is None:
        return c
    if isinstance(src, list):
        for f in src:
            if "configureMagicPacket" in f and "ignoreUnsupportedAttribute" in f:
                c.lines.append(MAGIC)
            else:
                raise Unsupported("configure array")
        return c
    m = re.match(r"(?:async )?\(device(?:, (\w+)(?:, \w+)?)?\) => \{", src)
    if not m:
        raise Unsupported("configure form")
    body = src[m.end():src.rindex("}")]
    if m.group(1) and m.group(1) != "coordinatorEndpoint":
        # another name of the coordinator endpoint (`cordinatorEndpoint` in heiman.ts)
        body = re.sub(r"(?<![\w.$])%s(?![\w$])" % re.escape(m.group(1)), "coordinatorEndpoint", body)
    body = LOCAL_TIME.sub(lambda m: f'await {m.group(2)}.writeLocalTime("{m.group(3)}", "{m.group(1)}", {m.group(4) or "{}"});', body)
    c.stmts(body, {})
    return c


# --- definition ---------------------------------------------------------------------------------
FINGERPRINT_KEYS = {"modelID": "model_id", "manufacturerName": "manufacturer_name", "applicationVersion": "app_version",
                    "priority": "priority", "softwareBuildID": "sw_build_id", "type": "type",
                    "manufacturerID": "manufacturer_id", "dateCode": "date_code", "hardwareVersion": "hardware_version",
                    "stackVersion": "stack_version", "zclVersion": "zcl_version", "powerSource": "power_source",
                    "endpoints": "endpoints"}
ENDPOINT_KEYS = {"ID": "id", "profileID": "profile_id", "deviceID": "device_id",
                 "inputClusters": "input_clusters", "outputClusters": "output_clusters"}


def fingerprint(f):
    if set(f) - set(FINGERPRINT_KEYS):
        raise Unsupported(f"fingerprint {sorted(set(f) - set(FINGERPRINT_KEYS))}")

    def endpoint(e):
        if set(e) - set(ENDPOINT_KEYS):
            raise Unsupported(f"fingerprint endpoint {sorted(set(e) - set(ENDPOINT_KEYS))}")
        return "#{ " + ", ".join(f"{ENDPOINT_KEYS[k]}: {json.dumps(v)}" for k, v in e.items()) + " }"

    parts = []
    for k, v in f.items():
        value = ("[" + ", ".join(endpoint(e) for e in v) + "]" if k == "endpoints"
                 else q(v) if isinstance(v, str) else json.dumps(v))
        parts.append(f"{FINGERPRINT_KEYS[k]}: {value}")
    return "#{ " + ", ".join(parts) + " }"


def endpoint_fn(src):
    m = re.fullmatch(r"\(?\w*\)? => \((\{[^}]*\})\)", re.sub(r"\s+", " ", src.strip()))
    if m:
        return js_obj(m.group(1))
    m = re.search(r"return (\{[^}]*\});?\s*\}?\s*$", src.strip())
    if not m or "if" in src or "?" in src:
        raise Unsupported("endpoint function")
    return js_obj(m.group(1))


# onEvent handlers recognised by their source (whitespace collapsed) -> an extend
ON_EVENTS = {
    # lib/legrand.ts readInitialBatteryState
    'async (event) => { if (event.type === "deviceAnnounce") { const endpoint = event.data.device.getEndpoint(1); '
    'await endpoint.read("genPowerCfg", ["batteryVoltage"], exports.legrandOptions); } }':
        "legrand::read_initial_battery_state()",
    # legrand.ts 412015 / 412175: m.reconfigureReportingsOnDeviceAnnounce written out
    "async (event) => { /** * The DIN power consumption module loses the configure reporting * after device restart/powerloss. * * We reconfigure the reporting at deviceAnnounce. */ if (event.type === \"deviceAnnounce\") { for (const endpoint of event.data.device.endpoints) { for (const c of endpoint.configuredReportings) { await endpoint.configureReporting(c.cluster.name, [ { // @ts-expect-error dynamic, expected correct since already applied attribute: c.attribute.name, minimumReportInterval: c.minimumReportInterval, maximumReportInterval: c.maximumReportInterval, reportableChange: c.reportableChange, }, ]); } } } }":
        "reconfigure_reportings_on_device_announce()",
    # lidl.ts PSBZS A1: after a successful interview, reset frost guard and frost alarm (a
    # failure is ignored)
    "async (event) => { if (event.type === \"deviceInterview\" && event.data.status === \"successful\") { // dirty hack: reset frost guard & frost alarm to get the initial state // wait 10 seconds to ensure configure is done await utils.sleep(10000); const endpoint = event.data.device.getEndpoint(1); try { await tuya.sendDataPointBool(endpoint, 109, false); await tuya.sendDataPointBool(endpoint, 108, false); } catch { // ignore, just prevent any crashes } } }":
        "extend(#{ on_event: [#{ events: [\"deviceInterview:successful\"], actions: [zcl::wait(10000), "
        "zcl::for_endpoints([1], [zcl::attempt([tuya::send_dp(109, tuya::DP_BOOL, false), "
        "tuya::send_dp(108, tuya::DP_BOOL, false)])])] }] })",
}

CURRENT = {}  # the definition being emitted
NOTES = []  # header comments the translators add for it


def emit(d):
    CURRENT.clear()
    CURRENT.update(d)
    NOTES.clear()
    LOCAL_FZ.clear()
    on_event = []
    if d["on_event"]:
        src = re.sub(r"\s+", " ", d["on_event"])
        if src not in ON_EVENTS:
            raise Unsupported("onEvent")
        on_event = [ON_EVENTS[src]]
    try:
        options = [expose(o) for o in (d["options"] or [])]
    except (ValueError, KeyError, SystemExit) as err:
        raise Unsupported(f"option {err}") from err
    meta = d["meta"] or {}
    notes = []
    ddr = meta.get("disableDefaultResponse")
    if isinstance(ddr, dict) and "fn" in ddr:
        ddr = entity_condition(ddr["fn"])
    elif ddr is not None and not isinstance(ddr, bool):
        raise Unsupported("meta disableDefaultResponse")
    # herdsman's legacy light converters (tz.light_*) read the light meta themselves: it becomes
    # their options ({LIGHT_ARGS}) instead of the light extend's arguments
    legacy_light = any("{LIGHT_ARGS}" in (TZ.get(n) or "") for n in d["to_zigbee"])
    # m.light's turnsOffAtBrightness1 only sets the meta: the meta is the extend's argument
    light_keys = ("applyRedFix", "moveToLevelWithOnOffDisable", "noOffTransitionWhenOff", "turnsOffAtBrightness1")
    if legacy_light:
        light_keys += ("supportsHueAndSaturation",)
    light_meta = {k: meta[k] for k in light_keys if k in meta}
    send_command = meta.get("tuyaSendCommand")
    if send_command is not None and (not isinstance(send_command, str) or "tuyaDatapoints" not in meta):
        raise Unsupported("meta tuyaSendCommand")
    datapoints = tuya_datapoints(meta["tuyaDatapoints"], send_command) if "tuyaDatapoints" in meta else None
    # tuyaBase({dp: true}) brings the datapoint converters: the datapoints extend follows it
    dp_base = any(e["name"] == "tuya.tuyaBase" and e["args"] and e["args"][0].get("dp") for e in d["extend"])
    if datapoints and "tuya.fz.datapoints" not in d["from_zigbee"] and not dp_base:
        raise Unsupported("tuyaDatapoints without tuya.fz.datapoints / tuyaBase({dp: true})")
    cover_meta = {k: meta[k] for k in ("coverInverted", "coverStateFromTilt", "coverPositionTiltDisableReport") if k in meta}
    battery_meta = meta.get("battery")
    battery_args = ""
    if battery_meta is not None:
        if not isinstance(battery_meta, dict) or set(battery_meta) - {"voltageToPercentage", "dontDividePercentage"}:
            raise Unsupported(f"meta battery {battery_meta}")
        parts = []
        if "voltageToPercentage" in battery_meta:
            parts.append(f"voltage_to_percentage: {voltage_curve(battery_meta['voltageToPercentage'])}")
        if battery_meta.get("dontDividePercentage"):
            parts.append("dont_divide_percentage: true")
        battery_args = ", ".join(parts)
    thermostat_meta = meta.get("thermostat")
    if thermostat_meta is not None and set(thermostat_meta) - {"dontMapPIHeatingDemand"}:
        raise Unsupported(f"meta thermostat {sorted(thermostat_meta)}")
    if any(not isinstance(v, bool) for v in cover_meta.values()):
        raise Unsupported(f"meta function {sorted(cover_meta)}")
    omit_optional = meta.get("omitOptionalLevelAndColorParams")
    if omit_optional is not None and not isinstance(omit_optional, bool):
        raise Unsupported("meta omitOptionalLevelAndColorParams function")
    enhanced_hue = meta.get("supportsEnhancedHue")
    if isinstance(enhanced_hue, dict) and "fn" in enhanced_hue:
        enhanced_hue = entity_condition(enhanced_hue["fn"])
    elif enhanced_hue is not None and not isinstance(enhanced_hue, bool):
        raise Unsupported("meta supportsEnhancedHue")
    pin_code_count = meta.get("pinCodeCount")
    if pin_code_count is not None and not isinstance(pin_code_count, int):
        raise Unsupported("meta pinCodeCount")
    # sinopeAlternateBacklightAutoDim: devices/sinop/base/local.rhai picks the lookup by model
    if set(meta) - {"sinopeAlternateBacklightAutoDim", "multiEndpoint", "multiEndpointSkip", "disableDefaultResponse", "disableActionGroup", "tuyaDatapoints", "tuyaSendCommand", "thermostat", "battery", "omitOptionalLevelAndColorParams", "publishDuplicateTransaction", "supportsEnhancedHue", "pinCodeCount"} - set(light_meta) - set(cover_meta):
        raise Unsupported(f"meta {sorted(set(meta))}")
    if light_meta:
        for k, v in list(light_meta.items()):
            if isinstance(v, dict) and "fn" in v and k == "moveToLevelWithOnOffDisable":
                light_meta[k] = {"condition": entity_manufacturer_condition(v["fn"])}
            elif not isinstance(v, bool):
                raise Unsupported(f"meta function {k}")
        lights = [e for e in d["extend"] if e["name"] in ("tuya.tuyaLight", "m.light")]
        if legacy_light and lights:
            raise Unsupported("legacy light converters next to a light extend")
        if not legacy_light and len(lights) != 1:
            raise Unsupported(f"meta {sorted(light_meta)} without one light extend")
    if light_meta and not legacy_light:
        a = dict(lights[0]["args"][0]) if lights[0]["args"] else {}
        for k, v in light_meta.items():
            if k == "applyRedFix":
                if "color" in a and a["color"]:
                    c = {} if a["color"] is True else dict(a["color"])
                    c["applyRedFix"] = v
                    a["color"] = c
            else:
                a[k] = v
        lights[0]["args"] = [a]
    exts = list(on_event)
    for e in d["extend"]:
        exts += extend(e)
        if datapoints and dp_base and "tuya.fz.datapoints" not in d["from_zigbee"] and e["name"] == "tuya.tuyaBase":
            exts.append(datapoints)
    polls = [x[len("__POLL__"):] for x in exts if x.startswith("__POLL__")]
    device_types = [x[len("__DEVICE_TYPE__"):] for x in exts if x.startswith("__DEVICE_TYPE__")]
    exts = [x for x in exts if not x.startswith(("__POLL__", "__DEVICE_TYPE__"))]
    # tuya.fz.datapoints / tz.datapoints: the datapoints extend (an extend, so in `extend`; without
    # its toZigbee when the definition only lists tuya.fz.datapoints)
    if datapoints and "tuya.fz.datapoints" in d["from_zigbee"]:
        exts.append(datapoints if "tuya.tz.datapoints" in d["to_zigbee"] else f"without_to_zigbee({datapoints})")
    fz = [x for x in (conv(n, FZ) for n in d["from_zigbee"] if n != "tuya.fz.datapoints") if x] + LOCAL_FZ
    tz = [x for x in (conv(n, TZ) for n in d["to_zigbee"] if n != "tuya.tz.datapoints") if x]
    keys = {"coverInverted": "cover_inverted", "coverStateFromTilt": "state_from_tilt",
            "coverPositionTiltDisableReport": "disable_report"}
    cm = ", ".join(f"{keys[k]}: true" for k, v in cover_meta.items() if v)
    fz = [x.replace("{COVER_META}", f"#{{ {cm} }}" if cm else "") for x in fz]
    # meta.battery is read by fz.battery, also the one of m.battery
    fz = [x.replace("{BATTERY_META}", f"#{{ {battery_args} }}" if battery_args else "") for x in fz]
    if battery_args:
        def with_meta(x):
            if x == "battery()":
                return f"battery(#{{ {battery_args} }})"
            if x.startswith("battery(#{ ") and "voltage_to_percentage" not in x and "dont_divide" not in x:
                return x.replace("battery(#{ ", f"battery(#{{ {battery_args}, ", 1)
            return x
        exts = [with_meta(x) for x in exts]
    dont_map = (thermostat_meta or {}).get("dontMapPIHeatingDemand")
    fz = [x.replace("{THERMOSTAT_META}", "#{ dont_map_pi_heating_demand: true }" if dont_map else "") for x in fz]
    tz = [x.replace("{COVER_META}", f"#{{ {cm} }}" if cm else "") for x in tz]
    # m.windowCovering brings tz.cover_position_tilt, which reads the definition's meta
    if cover_meta.get("coverPositionTiltDisableReport") and set(cover_meta) == {"coverPositionTiltDisableReport"}:
        wc = [i for i, x in enumerate(exts) if x.startswith("window_covering(#{ ")]
        if len(wc) == 1:
            exts[wc[0]] = exts[wc[0]].replace("window_covering(#{ ", "window_covering(#{ disable_report: true, ", 1)
            cover_meta = {}
    if cover_meta and not any("cover_position_tilt" in x for x in fz + tz):
        raise Unsupported(f"meta {sorted(cover_meta)} without cover converters")
    lm = ""
    for k in ("moveToLevelWithOnOffDisable", "noOffTransitionWhenOff"):
        v = light_meta.get(k)
        snake = re.sub(r"([A-Z0-9])", lambda m: "_" + m.group(1).lower(), k)
        if isinstance(v, dict):
            lm += f", {snake}: {v['condition']}"
        elif v:
            lm += f", {snake}: true"
    tz = [t.replace("{LIGHT_META}", lm) for t in tz]
    snake = {"applyRedFix": "apply_red_fix", "moveToLevelWithOnOffDisable": "move_to_level_with_on_off_disable",
             "noOffTransitionWhenOff": "no_off_transition_when_off", "turnsOffAtBrightness1": "turns_off_at_brightness1",
             "supportsHueAndSaturation": "supports_hue_and_saturation"}
    la = ", ".join(f"{snake[k]}: {v['condition'] if isinstance(v, dict) else 'true'}"
                   for k, v in light_meta.items() if v)
    tz = [t.replace("{LIGHT_ARGS}", f"#{{ {la} }}" if la else "") for t in tz]
    set_custom_clusters(d)
    cfg = configure(d["configure"])
    exposes_fn_lines = None
    if isinstance(d["exposes"], dict):
        try:
            exposes_fn_lines = exposes_fn.closure(d)
        except exposes_fn.Unsupported as err:
            raise Unsupported(str(err)) from err
    L = [f"// {d['vendor']} {d['model']} — {d['description']}",
         f"// Port of the zigbee-herdsman-converters definition (src/devices/{d.get('file', 'tuya.js')[:-3]}.ts, {q(d['model'])})."]
    L += [f"// {n}" for n in notes + NOTES] + ["", "device(#{"]
    if d["zigbee_model"]:
        L.append(f"    zigbee_model: [{', '.join(q(z) for z in d['zigbee_model'])}],")
    if d["fingerprint"]:
        L += ["    fingerprint: ["] + [f"        {fingerprint(f)}," for f in d["fingerprint"]] + ["    ],"]
    L += [f"    model: {q(d['model'])},", f"    vendor: {q(d['vendor'])},", f"    description: {q(d['description'])},"]
    if ddr:
        L.append(f"    disable_default_response: {ddr if isinstance(ddr, str) else 'true'},")
    if omit_optional:
        L.append("    omit_optional_level_and_color_params: true,")
    if pin_code_count is not None:
        L.append(f"    pin_code_count: {pin_code_count},")
    if enhanced_hue:
        L.append(f"    supports_enhanced_hue: {enhanced_hue if isinstance(enhanced_hue, str) else 'true'},")
    publish_duplicate = meta.get("publishDuplicateTransaction")
    if publish_duplicate is not None and not isinstance(publish_duplicate, bool):
        raise Unsupported("meta publishDuplicateTransaction function")
    if publish_duplicate:
        L.append("    publish_duplicate_transaction: true,")
    action_group = meta.get("disableActionGroup")
    if action_group is not None and not isinstance(action_group, bool):
        raise Unsupported("meta disableActionGroup function")
    if action_group:
        L.append("    disable_action_group: true,")
    if d["white_label"]:
        L.append("    white_label: [")
        for w in d["white_label"]:
            # findByDevice: `vendor: match.vendor ?? definition.vendor`
            parts = [f"vendor: {q(w.get('vendor', d['vendor']))}", f"model: {q(w['model'])}"]
            if w.get("description"):
                parts.append(f"description: {q(w['description'])}")
            if w.get("fingerprint"):
                parts.append("fingerprint: [" + ", ".join(fingerprint(f) for f in w["fingerprint"]) + "]")
            L.append("        #{ " + ", ".join(parts) + " },")
        L.append("    ],")
    if d["ota"]:
        L.append("    ota: true,")
    dt = cfg.device_type or (device_types[-1] if device_types else None)
    if dt:
        L.append(f"    device_type: {q(dt)},")
    if d["endpoint"] and inline.endpoints(d["endpoint"]):
        L.append(f"    endpoints: {inline.endpoints(d['endpoint'])},")
    elif d["endpoint"]:
        eps = endpoint_fn(d["endpoint"])
        L.append(f"    endpoints: #{{ {', '.join(f'{q(k) if not k.isidentifier() or k in ('default',) else k}: {v}' for k, v in eps.items())} }},")
    if meta.get("multiEndpoint"):
        L.append("    multi_endpoint: true,")
    if meta.get("multiEndpointSkip"):
        L.append(f"    multi_endpoint_skip: {json.dumps(meta['multiEndpointSkip'])},")
    if options:
        L += ["", "    options: ["] + [f"        {o}," for o in options] + ["    ],"]
    if exposes_fn_lines:
        L += [""] + exposes_fn_lines
    elif d["exposes"]:
        try:
            lines = [f"        {expose(x)}," for x in d["exposes"]]
        except (ValueError, KeyError, SystemExit) as err:
            raise Unsupported(f"expose {err}") from err
        L += ["", "    exposes: ["] + lines + ["    ],"]
    if fz:
        L += ["", f"    from_zigbee: [{', '.join(fz)}],"]
    if tz:
        L.append(f"    to_zigbee: [{', '.join(tz)}],")
    if exts:
        L += ["", "    extend: ["] + [f"        {x}," for x in exts] + ["    ],"]
    if polls:
        L.append(f"    poll: [{', '.join(polls)}],")
    if cfg.lines:
        L += ["", "    configure: ["] + [f"        {indent(x, 8)}," for x in cfg.lines] + ["    ],"]
    L.append("});")
    # base modules of the vendor (devices/<vendor>/base/<name>.rhai) the converters use
    body = "\n".join(L)
    imports = [f'import "{m}";' for m in sorted(set(re.findall(r"\b(local)::", body)))]
    if imports:
        at = L.index("device(#{")
        L[at:at] = imports + [""]
    # devices/<vendor>/ (definitions of herdsman's tuya.ts stay in devices/tuya/ as before)
    folder = "tuya" if d.get("file", "tuya.js") == "tuya.js" else re.sub(r"[^a-z0-9]+", "_", d["vendor"].lower()).strip("_")
    out_dir = os.environ.get("TUYA_OUT") or os.path.join(ROOT, "devices", folder)
    os.makedirs(out_dir, exist_ok=True)
    path = os.path.join(out_dir, re.sub(r"[^a-z0-9]", "_", d["model"].lower()) + ".rhai")
    open(path, "w").write("\n".join(L) + "\n")
    return path


def main(argv):
    defs = {d["model"]: d for d in json.load(open(DEFS))}
    if argv and argv[0] == "--batch":
        kind = argv[1]
        dp = len(argv) > 2 and argv[2] == "dp"
        models = [m for m, x in defs.items() if x["kind"] == kind and x["dp"] == dp]
    elif argv and argv[0] == "--models-file":
        # one model per line (models may contain spaces), e.g. coverage.js --missing | cut -f2
        models = [l.strip() for l in open(argv[1]) if l.strip()]
    else:
        models = argv
    ok, skipped = [], []
    for m in models:
        try:
            emit(defs[m])
            ok.append(m)
        except Unsupported as e:
            skipped.append((m, str(e)))
    print(json.dumps({"ok": ok, "skipped": skipped}))


if __name__ == "__main__":
    main(sys.argv[1:])
