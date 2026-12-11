"""Local converters of herdsman's device files (`fzLocal` / `tzLocal`, inline objects),
recognised by a needle in their source: `(needle, "fz::" | "tz::", Rhai)`, the first match wins.

`{CLUSTER}` / `{TYPES}` in the Rhai become the converter's cluster and types; `{LIGHT_META}` the
definition's light meta (`translate.meta`). A `local::` entry is a function of the vendor's base
module (devices/<vendor>/base/local.rhai); the script gets `import "local";`. Take each
translation from the converter's source in the dump and test it against herdsman's JavaScript.
"""

REPORT = '["attributeReport", "readResponse"]'

# local converters of devices/tuya.ts, recognised by their source; `local::` ones are in the base
# module devices/tuya/base/local.rhai (the script gets `import "local";`)
LOCAL = [
    ("scene_${msg.endpoint.ID}", "fz::", "local::fz_ts0726_action()"),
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
    (
        '14: "zigbee_unlock",',
        "fz::",
        '#{ cluster: "closuresDoorLock", types: ["raw"], convert: |msg, meta| { '
        'let b = msg.data.raw; let names = #{ "13": "lock", "14": "zigbee_unlock", "3": "rfid_unlock", "0": "keypad_unlock" }; '
        "let at = |i| if i < b.len() { names.get(`${b[i]}`) } else { () }; "
        'let v = at.call(4); if v == "lock" || v == "zigbee_unlock" { return #{ action: v }; } '
        "let v = at.call(3); if v == () { #{} } else { #{ action: v } } } }",
    ),
    (
        "{ autoRelockTime: value ? 1 : 0 }",
        "tz::",
        '#{ key: ["auto_relock"], convert_set: |key, value, meta| #{ actions: [zcl::write("closuresDoorLock", '
        '"autoRelockTime", "uint32", if js_truthy(value) { 1 } else { 0 })], state: #{ auto_relock: value } } }',
    ),
    # TS0201, WSD500A, IH-K009: no 200 % battery reports below 3 V
    ("zigbee-herdsman-converters/pull/8246", "fz::", "local::fz_ts0201_battery()"),
    # ZM-35H-Q, IH012-RT01 / RT02: PIR sensitivity and keep time
    ("const keeptimelookup = { 0: 30, 1: 60, 2: 120 }", "fz::", "local::fz_zm35hq_attr()"),
    (
        "61441: { value: utils.getFromLookup(value, { 30: 0, 60: 1, 120: 2 }), type: 0x20 }",
        "tz::",
        "local::tz_zm35hq_attr()",
    ),
    # TS0026, U86KCJ-ZP: scene buttons of cluster 65029
    ('"005f0c3b" ? msg.data[0] : msg.data[msg.data.length - 1]', "fz::", "local::fz_scenes_recall_scene_65029()"),
    ("53280", "tz::", "local::tz_ts0726_switch_mode()"),
    # TS0504B: white turns the RGB channels off
    ("const enableWhite = (color.isRGB()", "tz::", "tuya::tz_ts0504b_color()"),
    # TS0502B: color temperature of _TZB210_ue01a0s2 from the last two bytes of raw frames
    (
        "raw = msg.data.readUInt16LE(msg.data.length - 2)",
        "fz::",
        '#{ cluster: "lightingColorCtrl", types: ["raw"], convert: |msg, meta| { '
        'if meta.device.manufacturer_name != "_TZB210_ue01a0s2" { return (); } '
        "let b = msg.data.raw; if b.len() < 2 { return (); } "
        "let raw = b[b.len() - 2] + b[b.len() - 1] * 256; if raw > 1000 { return (); } "
        "#{ color_temp: (500.0 - raw * 347.0 / 1000.0).round().to_int() } } }",
    ),
    # ERS-10TZBVK-AA / ZG-101ZD: commandStopMove without parameters (command 0x47 of a raw frame)
    (
        "// commandStopMove without params",
        "fz::",
        '#{ cluster: "lightingColorCtrl", types: ["raw"], convert: |msg, meta| { '
        "let b = msg.data.raw; if b.len() < 3 || b[2] != 71 { return (); } "
        "if already_processed(msg, meta) { return (); } "
        'let payload = #{ action: postfix_with_endpoint_name("hue_stop", msg, meta) }; add_action_group(payload, msg); payload } }',
    ),
    # devices/legrand.ts: scene buttons by group ID (067755, WNRCB46WH)
    (
        '65517: "button_1",\n                65516: "button_2",\n                65515: "button_3",\n'
        '                65514: "button_4",\n            };\n            const groupId = msg.data.groupid;\n'
        "            const action = groupMap[groupId] ?? `recall_group_${groupId}`;",
        "fz::",
        '#{ cluster: "genScenes", types: ["commandRecall"], convert: |msg, meta| { '
        "let g = msg.data.groupid; "
        'let names = #{ "65517": "button_1", "65516": "button_2", "65515": "button_3", "65514": "button_4" }; '
        "let name = names.get(`${g}`); "
        "#{ action: if name == () { `recall_group_${g}` } else { name }, action_group: g } } }",
    ),
    # tzLocal.TS0505B_1_transitionFixesOnOffBrightness; {LIGHT_META}: the definition's light meta
    (
        "Workaround for issue 1: patch transition",
        "tz::",
        "tz::light_onoff_brightness(#{ transition_fix: true{LIGHT_META} })",
    ),
]


LOCAL += [
    # acova.ts: fz.thermostat with Acova's system modes; ALCANTARA2 publishes no temperature
    (
        "result.system_mode = utils.getFromLookup(msg.data.systemMode, constants.acovaThermostatSystemModes)",
        "fz::",
        '#{ cluster: "hvacThermostat", types: ' + REPORT + ", convert: |msg, meta| { "
        "let result = fz::thermostat().convert(msg, meta); "
        "if result != () && msg.data.systemMode != () { result.system_mode = get_from_lookup(msg.data.systemMode, "
        '[["0", "off"], ["1", "heat"], ["3", "auto"], ["4", "away_or_vacation"]]); } '
        'if meta.model == "ALCANTARA2" { result.local_temperature = (); } result } }',
    ),
    (
        "let systemMode = utils.getKey(constants.acovaThermostatSystemModes, value, undefined, Number);",
        "tz::",
        '#{ key: ["system_mode"], convert_set: |key, value, meta| { '
        'let mode = switch value { "off" => 0, "heat" => 1, "auto" => 3, "away_or_vacation" => 4 }; '
        'if mode == () { mode = switch value { "off" => 0, "auto" => 1, "cool" => 3, "heat" => 4, '
        '"emergency heating" => 5, "precooling" => 6, "fan_only" => 7, "dry" => 8, "Sleep" => 9, _ => value }; } '
        '#{ actions: [zcl::write("hvacThermostat", "systemMode", "enum8", mode)], state: #{ system_mode: value } } }, '
        'convert_get: |key, meta| [zcl::read("hvacThermostat", ["systemMode"])] }',
    ),
    # bituo_technik.ts bituo_fz.total_power / bituo_fz.energy_phases (devices/bituo_technik/base)
    (
        'result[utils.postfixWithEndpointName("total_power", msg, model, meta)] = msg.data.totalActivePower;',
        "fz::",
        "local::fz_total_power()",
    ),
    (
        'result[utils.postfixWithEndpointName("energy_phase_a", msg, model, meta)] = msg.data.currentTier1SummDelivered * factor;',
        "fz::",
        "local::fz_energy_phases()",
    ),
    # ctm.ts: the group a switch controls
    (
        "result.group_id = data.groupId;",
        "fz::",
        '#{ cluster: "ctmGroupConfig", types: ' + REPORT + ", convert: |msg, meta| { "
        "let result = #{}; if msg.data.groupId != () { result.group_id = msg.data.groupId; } result } }",
    ),
    # keen_home.ts: pressure from measuredValue, else attribute 32 in Pa
    (
        'const pressure = msg.data.measuredValue !== undefined ? msg.data.measuredValue : Number.parseFloat(msg.data["32"]) / 1000.0;',
        "fz::",
        '#{ cluster: "msPressureMeasurement", types: ' + REPORT + ", convert: |msg, meta| #{ pressure: "
        'if msg.data.measuredValue != () { msg.data.measuredValue } else { js_parse_float(msg.data["32"]) / 1000.0 } } }',
    ),
    # centralite.ts 3156105: running states and control sequence of a heat pump, then fz.thermostat
    (
        "const useTranslation = !!options.heat_pump_mode;",
        "fz::",
        '#{ cluster: "hvacThermostat", types: ' + REPORT + ", convert: |msg, meta| { "
        "if js_truthy(meta.options.heat_pump_mode) && msg.data.runningState != () { "
        "msg.data.runningState = switch msg.data.runningState { 1 => 0, 5 => 4, 7 => 6, 13 => 9, _ => msg.data.runningState }; } "
        "if msg.data.ctrlSeqeOfOper == 6 { msg.data.ctrlSeqeOfOper = 4; } "
        "fz::thermostat().convert(msg, meta) } }",
    ),
    # climax.ts KP-23EL-ZBS-ACE: the zone status bits of a keypad
    (
        "restore_reports: (zoneStatus & (1 << 5)) > 0,",
        "fz::",
        '#{ cluster: "ssIasZone", types: ["commandStatusChangeNotification"], convert: |msg, meta| { '
        "let z = msg.data.zonestatus; #{ tamper: (z & 4) > 0, battery_low: (z & 8) > 0, restore_reports: (z & 32) > 0 } } }",
    ),
    # javis.ts: the user and source of an unlock in genBasic attribute 0x4200 (a string, its UTF-8
    # bytes), and `lock` published 2 s later
    (
        'const data = utf8FromStr(msg.data["16896"]);',
        "fz::",
        'extend(#{ from_zigbee: [#{ cluster: "genBasic", types: ["attributeReport"], convert: |msg, meta| { '
        'let data = js_string(msg.data["16896"]).to_blob(); let at = |i| if i < data.len() { data[i] } else { () }; '
        'let result = #{ action: "unlock" }; let user = at.call(3); let source = at.call(5); '
        'let name = switch source { 0 => "pairing", 1 => "keypad", 2 => "rfid_card_unlock", 3 => "touch_unlock" }; '
        "if user != () { result.action_user = user; } if source != () { result.action_source = source; } "
        "if name != () { result.action_source_name = name; } result } }], "
        'responders: [#{ cluster: "genBasic", types: ["attributeReport"], respond: |msg, meta| '
        '[zcl::cancel_timers("lock"), zcl::timer("lock", 2000, zcl::publish_state(#{ action: "lock", state: "LOCK" }))] }] })',
    ),
    # leviton.ts DG3HL: its first level report after a mains cycle has transaction 1; restore
    # execute_if_off then
    (
        "// DG3HL does not announce after a mains cycle, but its first level report always uses TSN 1.",
        "fz::",
        'extend(#{ responders: [#{ cluster: "genLevelCtrl", types: ["attributeReport"], respond: |msg, meta| { '
        "let config = meta.state.level_config; "
        'if msg.data.currentLevel != () && msg.tsn == 1 && type_of(config) == "map" && config.execute_if_off == true { '
        '[zcl::write("genLevelCtrl", "options", "bitmap8", 1)] } else { [] } } }] })',
    ),
    # multir.ts MIR-SR100: ssIasWd startWarning with its own defaults
    (
        "const strobeLevel = { low: 0, medium: 1, high: 2, very_high: 3 };",
        "tz::",
        '#{ key: ["warning"], convert_set: |key, value, meta| { '
        'let modes = [["stop", 0], ["burglar", 1], ["fire", 2], ["emergency", 3], ["police_panic", 4], ["fire_panic", 5], ["emergency_panic", 6]]; '
        'let levels = [["low", 0], ["medium", 1], ["high", 2], ["very_high", 3]]; '
        'let mode = if js_truthy(value.mode) { value.mode } else { "emergency" }; '
        'let level = if js_truthy(value.level) { value.level } else { "medium" }; '
        'let strobe = value.strobe == true || value.strobe == "true" || value.strobe == "ON"; '
        "let info = (get_from_lookup(mode, modes) << 4) + (if strobe { 4 } else { 0 }) + get_from_lookup(level, levels); "
        '#{ actions: [zcl::command("ssIasWd", "startWarning", #{ startwarninginfo: info, '
        "warningduration: if value.duration != () { value.duration } else { 10 }, "
        "strobedutycycle: if value.strobe_duty_cycle != () { value.strobe_duty_cycle * 10 } else { 0 }, "
        "strobelevel: if value.strobe_level != () { get_from_lookup(value.strobe_level, levels) } else { 2 } })], "
        "state: #{ warning: value } } } }",
    ),
    # slacky_diy.ts: the model number of the device (genOnOffSwitchCfg 0xf002, enum8)
    (
        "const lookup = { model_0: 0, model_1: 1, model_2: 2, model_3: 3, model_4: 4, model_5: 5 };",
        "tz::",
        '#{ key: ["door_device_number", "switch_device_number"], convert_set: |key, value, meta| { '
        'let number = get_from_lookup(value, [["model_0", 0], ["model_1", 1], ["model_2", 2], ["model_3", 3], ["model_4", 4], ["model_5", 5]]); '
        "let state = #{}; state[key] = value; "
        '#{ actions: [zcl::write("genOnOffSwitchCfg", 0xf002, "enum8", number)], state: state } }, convert_get: |key, meta| [zcl::read("genOnOffSwitchCfg", [0xf002])] }',
    ),
    # vesternet.ts: firmware 2.5.3_r20 reports the battery as 0..100
    (
        'const dontDividePercentage = meta.device.softwareBuildID === "2.5.3_r20";',
        "fz::",
        '#{ cluster: "genPowerCfg", types: ' + REPORT + ", convert: |msg, meta| { let payload = #{}; "
        "let p = msg.data.batteryPercentageRemaining; "
        'if p != () && p < 255 { payload.battery = precision_round(if meta.device.sw_build_id == "2.5.3_r20" { p } else { p / 2.0 }, 2); } '
        "payload } }",
    ),
    # miele.ts KM6839: the zones of an induction hob (devices/miele/base)
    ("const zones = decodeZones(data, KM6839_ZONE_LAYOUT);", "fz::", "local::fz_km6839()"),
    # smartthings.ts: presence, false again after options.presence_timeout (100 s)
    (
        "const timer = setTimeout(() => publish({ presence: false }), timeout * 1000).unref();",
        "fz::",
        "local::fz_presence({CLUSTER}, {TYPES})",
    ),
    (
        'await entity.command("genIdentify", "identify", { identifytime: value }, utils.getOptions(meta.mapped, entity));',
        "tz::",
        '#{ key: ["beep"], convert_set: |key, value, meta| #{ actions: [zcl::command("genIdentify", "identify", #{ identifytime: value })] } }',
    ),
    # shinasystem.ts PMM-300Z3: newer firmware needs a poll of currentSummReceived
    (
        '"Poll summ received converter not supported for device"',
        "fz::",
        'extend(#{ from_zigbee: [#{ cluster: "haElectricalMeasurement", types: ["attributeReport"], '
        "options: [e::no_occupancy_since_false()], convert: |msg, meta| () }], "
        'responders: [#{ cluster: "haElectricalMeasurement", types: ["attributeReport"], respond: |msg, meta| { '
        "let d = meta.device; "
        'if ((d.model_id == "PMM-300Z3" && d.app_version >= 9) || (d.model_id == "PMM-300Z2" && d.app_version >= 8)) && js_truthy(msg.data.rmsCurrent) { '
        '[zcl::optional(zcl::read("seMetering", ["currentSummReceived"], #{ endpoint: msg.endpoint }))] } else { [] } } }] })',
    ),
    # shinasystem.ts GCM-300Z: the valve state, and a read of close_remain_timeout (0x9007)
    (
        'await endpoint.read("genOnOff", [0x9007]); // for update : close_remain_timeout',
        "fz::",
        'extend(#{ from_zigbee: [#{ cluster: "genOnOff", types: ' + REPORT + ", convert: |msg, meta| "
        'if msg.data.onOff != () { #{ gas_valve_state: if msg.data.onOff == 1 { "OPEN" } else { "CLOSE" } } } }], '
        'responders: [#{ cluster: "genOnOff", types: ' + REPORT + ", respond: |msg, meta| "
        'if msg.data.onOff != () { [zcl::read("genOnOff", [0x9007], #{ endpoint: 1 })] } else { [] } }] })',
    ),
    (
        'const lookup = { CLOSE: "off" }; // open is not supported.',
        "tz::",
        '#{ key: ["gas_valve_state"], convert_set: |key, value, meta| { '
        'let state = get_from_lookup(value, [["CLOSE", "off"]]); '
        '#{ actions: [zcl::command("genOnOff", state, #{})], state: #{ gas_valve_state: value } } }, '
        'convert_get: |key, meta| [zcl::read("genOnOff", ["onOff"])] }',
    ),
    # lixee.ts ZiPulses: the metering settings (unitOfMeasure by name)
    ("payload.unitOfMeasure = unitsZiPulses[val];", "fz::", "local::fz_zipulses()"),
    ("const val = unitsZiPulses.indexOf(value);", "tz::", "local::tz_zipulses()"),
    # lytko.ts: the sensor type and target first of a thermostat (manufacturer 0x7777)
    (
        'result[`sensor_type_${ep}`] = sensorTypes[(0, utils_1.toNumber)(msg.data["30464"])];',
        "fz::",
        "local::fz_thermostat()",
    ),
    (
        "const payload = { 30464: { value: newValue, type: zigbee_herdsman_1.Zcl.DataType.ENUM8 } };",
        "tz::",
        "local::tz_thermostat()",
    ),
    # moes.ts ADCBZI01: the motor calibration
    (
        "return { calibration: adcbziCalibrationFrom[msg.data.tuyaMotorReversal] ?? String(msg.data.tuyaMotorReversal) };",
        "fz::",
        '#{ cluster: "closuresWindowCovering", types: '
        + REPORT
        + ", convert: |msg, meta| { let v = msg.data.tuyaMotorReversal; "
        'if v != () { let name = switch v { 0 => "stop", 1 => "calibrate", 2 => "calibrate_reverse" }; '
        "#{ calibration: if name != () { name } else { js_string(v) } } } } }",
    ),
    (
        "const v = adcbziCalibrationTo[value];",
        "tz::",
        '#{ key: ["calibration"], convert_set: |key, value, meta| { '
        'let v = switch value { "stop" => 0, "calibrate" => 1, "calibrate_reverse" => 2 }; '
        "if v == () { throw `calibration: invalid value '${js_string(value)}'`; } "
        '#{ actions: [zcl::write("closuresWindowCovering", "tuyaMotorReversal", "enum8", v)], state: #{ calibration: value } } }, '
        'convert_get: |key, meta| [zcl::read("closuresWindowCovering", ["tuyaMotorReversal"])] }',
    ),
    # profalux.ts MAI-ZTP20F: up / down / stop of a remote
    (
        'return { action: msg.data.movemode === 1 ? "down" : "up" };',
        "fz::",
        '#{ cluster: "genLevelCtrl", types: ["commandMove", "commandMoveWithOnOff"], convert: |msg, meta| { '
        'if already_processed(msg, meta) { return (); } #{ action: if msg.data.movemode == 1 { "down" } else { "up" } } } }',
    ),
    (
        'return { action: "stop" };\n        }',
        "fz::",
        '#{ cluster: "genLevelCtrl", types: ["commandStop", "commandStopWithOnOff"], convert: |msg, meta| { '
        'if already_processed(msg, meta) { return (); } #{ action: "stop" } } }',
    ),
    # muller_licht.ts: a scene in a genBasic write
    (
        'const payload = { action: `scene_${msg.data["16389"]}` };',
        "fz::",
        '#{ cluster: "genBasic", types: ["write"], convert: |msg, meta| { '
        'let payload = #{ action: `scene_${js_string(msg.data["16389"])}` }; add_action_group(payload, msg); payload } }',
    ),
    # schneider_electric.ts (devices/schneider_electric/base)
    (
        "result.dimmer_mode = constants.wiserDimmerControlMode[msg.data.wiserControlMode];",
        "fz::",
        "local::fz_wiser_lighting_ballast_configuration()",
    ),
    (
        'await entity.write("lightingBallastCfg", { wiserControlMode: utils.getKey(constants.wiserDimmerControlMode, value, value, Number) }',
        "tz::",
        "local::tz_wiser_dimmer_mode()",
    ),
    ('const data = msg.data.deviceInfo.split(",");', "fz::", "local::fz_wiser_device_info()"),
    (
        'const keypadLockout = utils.getKey(constants.keypadLockoutMode, value, value, Number);\n            await entity.write("hvacUserInterfaceCfg", { keypadLockout });\n            entity.saveClusterAttributeKeyValue',
        "tz::",
        "local::tz_wiser_keypad_lockout()",
    ),
    # schneider_electric.ts 41ECSFWMZ-VW: "on" is the fan's low speed
    (
        'if (value.toLowerCase() === "on")\n                value = "low";',
        "tz::",
        '#{ key: ["fan_mode", "fan_state"], convert_set: |key, value, meta| { assert_string(value); '
        'tz::fan_mode().convert_set(key, if value.to_lower() == "on" { "low" } else { value }, meta) }, '
        'convert_get: |key, meta| [zcl::read("hvacFanCtrl", ["fanMode"])] }',
    ),
    # xyzroe.ts zigusb_restart_interval: power the USB port off for `restart` s; the onOff
    # reporting interval
    (
        'await entity.command("genOnOff", "onWithTimedOff", { ctrlbits: 0, ontime: Math.round(value * 10), offwaittime: 0 });\n                return { state: { [key]: value } };',
        "tz::",
        '#{ key: ["restart", "interval"], convert_set: |key, value, meta| { assert_number(value, key); '
        "let state = #{}; state[key] = value; "
        'let action = if key == "restart" { zcl::command("genOnOff", "onWithTimedOff", #{ ctrlbits: 0, ontime: math_round(value * 10), offwaittime: 0 }) } '
        'else { zcl::report("genOnOff", "onOff", value, value, 0) }; '
        "#{ actions: [action], state: state } } }",
    ),
    # niko.ts manuSpecificNikoConfig (devices/niko/base)
    ('state.child_lock = msg.data.outletChildLock === 0 ? "LOCK" : "UNLOCK";', "fz::", "local::fz_outlet_config()"),
    ('outletChildLock: value.toLowerCase() === "lock" ? 0 : 1,', "tz::", "local::tz_outlet_child_lock()"),
    (
        'await entity.write("manuSpecificNikoConfig", { ledEnable: value ? 1 : 0 });\n                await entity.read("manuSpecificNikoConfig", ["outletLedColor"]);',
        "tz::",
        "local::tz_led_enable(true)",
    ),
    (
        'await entity.write("manuSpecificNikoConfig", { ledEnable: value ? 1 : 0 });\n                return',
        "tz::",
        "local::tz_led_enable(false)",
    ),
    (
        'const ledColorMap = { 0: "OFF", 255: "ON", 65280: "Blue", 16711680: "Red", 16777215: "Purple" };',
        "fz::",
        # 552-72201, its only user, has no `meta`
        "local::fz_switch_config(false)",
    ),
    ("throw new Error(`led_color was called with an invalid value (${value})`);", "tz::", "local::tz_led_color()"),
    # yale.ts ZYA-C4-MOD-S (devices/yale/base)
    (
        "// reset tamper and battery_low values as these will not self clear and will also be re-reported by device",
        "fz::",
        "local::c4_alarm()",
    ),
    (
        "result.number_schedule_slots_per_user = data.numberScheduleSlotsPerUser;",
        "fz::",
        "local::fz_c4_assa_lock_attribute()",
    ),
    (
        'await entity.write("manuSpecificAssaDoorLock", { autoLockTime: (0, utils_1.getFromLookup)(value, lookup) }',
        "tz::",
        'local::tz_c4_setting("auto_lock_time", "autoLockTime", [["off", 0], ["30seconds", 30], ["60seconds", 60], ["2minutes", 120], ["3minutes", 180]])',
    ),
    (
        'await entity.write("manuSpecificAssaDoorLock", { volume: (0, utils_1.getFromLookup)(value, lookup) }',
        "tz::",
        'local::tz_c4_setting("volume", "volume", [["silent", 1], ["low", 2], ["high", 3]])',
    ),
    # owon.ts PC321 (devices/owon/base)
    ("if (msg.data.owonL1Energy !== undefined) {", "fz::", "local::fz_pc321_metering()"),
    (
        'await entity.command("owonClearMetering", "owonClearMeasurementData", {}, { disableDefaultResponse: true });',
        "tz::",
        '#{ key: ["clear_metering"], convert_set: |key, value, meta| #{ actions: [zcl::command("owonClearMetering", "owonClearMeasurementData", #{}, #{ disable_default_response: true })] } }',
    ),
    # plugwise.ts 106-03 (devices/plugwise/base)
    ("// Reports pIHeatingDemand between 0 and 100 already", "fz::", "local::fz_thermostat()"),
    ("// Tom does not automatically send back updated value so ask for it", "tz::", "local::tz_valve_position()"),
    ("const val = utils.getKey(plugwisePushForceLookup, value, value, Number);", "tz::", "local::tz_push_force()"),
    (
        "const val = utils.getKey(plugwiseRadioStrengthLookup, value, value, Number);",
        "tz::",
        "local::tz_radio_strength()",
    ),
    (
        'await entity.command("hvacThermostat", "plugwiseCalibrateValve", {}, { srcEndpoint: 11, disableDefaultResponse: true });',
        "tz::",
        '#{ key: ["calibrate_valve"], convert_set: |key, value, meta| #{ actions: [zcl::command("hvacThermostat", "plugwiseCalibrateValve", #{}, '
        "#{ src_endpoint: 11, disable_default_response: true })], state: #{ calibrate_valve: value } } }",
    ),
    # stelpro.ts HT402 (devices/stelpro/base)
    ("// 'Eco' mode is translated into 'auto' here", "fz::", "local::fz_thermostat()"),
    (
        "return { power: msg.data.power };",
        "fz::",
        '#{ cluster: "hvacThermostat", types: '
        + REPORT
        + ", convert: |msg, meta| if msg.data.power != () { #{ power: msg.data.power } } }",
    ),
    (
        "return { energy: msg.data.energy / 1000 };",
        "fz::",
        '#{ cluster: "hvacThermostat", types: '
        + REPORT
        + ", convert: |msg, meta| if msg.data.energy != () { #{ energy: msg.data.energy / 1000.0 } } }",
    ),
    ('throw new Error("Peak demand duration must be between 0 and 18 hours");', "tz::", "local::tz_peak_demand_icon()"),
    (
        'throw new Error("Outdoor temperature must be between -32 and 119 degrees Celsius");',
        "tz::",
        "local::tz_outdoor_temperature_display()",
    ),
    # perenio.ts PEHWE20
    (
        "result.last_message_rssi = msg.data.lastMessageRssi;",
        "fz::",
        '#{ cluster: "haDiagnostic", types: ' + REPORT + ", convert: |msg, meta| { let r = #{}; "
        "if msg.data.lastMessageLqi != () { r.last_message_lqi = msg.data.lastMessageLqi; } "
        "if msg.data.lastMessageRssi != () { r.last_message_rssi = msg.data.lastMessageRssi; } r } }",
    ),
    (
        'const property = utils.postfixWithEndpointName("switch_type", msg, model, meta);\n                result[property] = switchTypeLookup[msg.data.presentValue];',
        "fz::",
        '#{ cluster: "genMultistateValue", types: ' + REPORT + ", convert: |msg, meta| { let r = #{}; "
        'if msg.data.presentValue != () { let t = switch msg.data.presentValue { 1 => "momentary_state", 16 => "maintained_state", '
        '204 => "maintained_toggle", 205 => "momentary_release", 220 => "momentary_press" }; '
        'if t != () { r[postfix_with_endpoint_name("switch_type", msg, meta)] = t; } } r } }',
    ),
    (
        "momentary_state: 0x0001,",
        "tz::",
        '#{ key: ["switch_type"], convert_set: |key, value, meta| { assert_string(value, key); '
        '#{ actions: [zcl::write("genMultistateValue", "presentValue", "uint16", get_from_lookup(value, [["momentary_state", 1], '
        '["maintained_state", 16], ["maintained_toggle", 204], ["momentary_release", 205], ["momentary_press", 220]]))], '
        'state: #{ switch_type: value } } }, convert_get: |key, meta| [zcl::read("genMultistateValue", ["presentValue"])] }',
    ),
    # danfoss.ts 140F1170: the floor sensor is the local temperature; running while below the setpoint
    (
        "result.floor_temperature = result.local_temperature;",
        "fz::",
        '#{ cluster: "hvacThermostat", types: ' + REPORT + ", convert: |msg, meta| { "
        "let result = fz::thermostat().convert(msg, meta); if result == () { result = #{}; } "
        "if result.local_temperature != () { result.floor_temperature = result.local_temperature; } "
        "let t = if result.local_temperature != () { result.local_temperature } else { meta.state.local_temperature }; "
        "let sp = if result.occupied_heating_setpoint != () { result.occupied_heating_setpoint } else { meta.state.occupied_heating_setpoint }; "
        'if t != () && sp != () { result.running_state = if t < sp { "heat" } else { "idle" }; } result } }',
    ),
    (
        "return { room_temperature: value !== null && value !== -32768 ? (0, utils_1.precisionRound)(value, 2) / 100 : null };",
        "fz::",
        '#{ cluster: "msTemperatureMeasurement", types: '
        + REPORT
        + ", convert: |msg, meta| { let v = msg.data.measuredValue; "
        "if v != () { #{ room_temperature: if v != -32768 { precision_round(v, 2) / 100.0 } else { () } } } } }",
    ),
    (
        "// Work around the thermostat display clamp when crossing below 15C.",
        "tz::",
        '#{ key: ["occupied_heating_setpoint"], convert_set: |key, value, meta| { assert_number(value, key); let actions = []; '
        'if value < 15 { actions += [zcl::write("hvacThermostat", "occupiedHeatingSetpoint", "int16", 1500), zcl::wait(3000)]; } '
        'actions.push(zcl::write("hvacThermostat", "occupiedHeatingSetpoint", "int16", math_round(value * 100))); '
        "#{ actions: actions, state: #{ occupied_heating_setpoint: value } } }, "
        'convert_get: |key, meta| [zcl::read("hvacThermostat", ["occupiedHeatingSetpoint"])] }',
    ),
    # linptech.ts ES1ZZ(TY): radar settings in manuSpecificTuya2, illuminance from the raw frame
    (
        'result.target_distance = msg.data["57354"];',
        "fz::",
        '#{ cluster: "manuSpecificTuya2", types: ["attributeReport"], convert: |msg, meta| { let r = #{}; '
        'for f in [["57354", "target_distance"], ["57355", "motion_detection_distance"], ["57348", "motion_detection_sensitivity"], '
        '["57349", "static_detection_sensitivity"], ["57345", "presence_keep_time"]] { if msg.data[f[0]] != () { r[f[1]] = msg.data[f[0]]; } } '
        'if msg.data["57353"] != () { r.led_indicator = msg.data["57353"] == 1; } r } }',
    ),
    (
        "const measuredValue = Number(buffer[7]) * 256 + Number(buffer[6]);",
        "fz::",
        '#{ cluster: "msIlluminanceMeasurement", types: ["raw"], convert: |msg, meta| { let b = msg.data.raw; '
        "let v = b.byte(7) * 256 + b.byte(6); #{ illuminance: if v == 0 { 0 } else { math_round(10.0 ** ((v - 1) / 10000.0)) } } } }",
    ),
    (
        'await entity.write("manuSpecificTuya2", { 57355: { value, type: 0x21 } });',
        "tz::",
        '#{ key: ["motion_detection_distance", "motion_detection_sensitivity", "static_detection_sensitivity", "led_indicator"], '
        'convert_set: |key, value, meta| { if key != "led_indicator" { assert_number(value, key); } '
        '#{ actions: [switch key { "motion_detection_distance" => zcl::write("manuSpecificTuya2", 57355, "uint16", value), '
        '"motion_detection_sensitivity" => zcl::write("manuSpecificTuya2", 57348, "uint8", value), '
        '"static_detection_sensitivity" => zcl::write("manuSpecificTuya2", 57349, "uint8", value), '
        '_ => zcl::write("manuSpecificTuya2", 57353, "bool", if js_truthy(value) { 1 } else { 0 }) }] } } }',
    ),
    # tuya.ts fzLocal / tzLocal (devices/tuya/base)
    (
        "const bottom = N < 50 ? 0 : Math.round(utils.mapNumberRange(N, 50, 100, 0, 100));",
        "fz::",
        "local::fz_dual_rail()",
    ),
    (
        'const goTo = async (lift) => await entity.command("closuresWindowCovering", "goToLiftPercentage"',
        "tz::",
        "local::tz_dual_rail()",
    ),
    (
        "const be4 = (n) => [(n >>> 24) & 0xff, (n >>> 16) & 0xff, (n >>> 8) & 0xff, n & 0xff];",
        "fz::",
        "local::fz_zt08_clock_sync()",
    ),
    ('await entity.command("genOnOff", "tuyaCountdown", { data });', "tz::", "local::tz_ts110e_countdown()"),
    ("result.temperature_breaker = lookup[value[0x05][0]];", "fz::", "local::fz_ts011f_thresholds()"),
    ('case "temperature_breaker": {', "tz::", "local::tz_ts011f_thresholds()"),
    ("zones: [{ zoneNum: 1, groupId: Number(value) }],", "tz::", "local::tz_miboxer_group()"),
    ("action: `light_1_${command}`,", "fz::", "local::fz_knob_light_on_off()"),
    ("action: `light_1_brightness${direction}`,", "fz::", "local::fz_knob_light_brightness()"),
    ("action: `light_1_colortemp${direction}`,", "fz::", "local::fz_knob_light_color_temp()"),
    ("action: `curtain_1_${action}`,", "fz::", "local::fz_knob_curtain()"),
    ("await bindSlotTS0601SmartSceneKnob(entity, slot, mode);", "tz::", "local::tz_knob_bind_all()"),
    ("return { state: { assignment_status: statusWaiting } };", "tz::", "local::tz_knob_assign_button_1()"),
    (
        "if (Number.isNaN(baseGroupId) || baseGroupId < 1 || baseGroupId > 65000)",
        "tz::",
        "local::tz_knob_set_base_group_id()",
    ),
    ("if (len > 10 && command === 0x0a && msg.data[7] === 0x0b", "fz::", "local::fz_hz_wt02_countdown()"),
    ("const scaledValue = value * 60; //", "tz::", "local::tz_hz_wt02_countdown()"),
    # easyiot.ts fzLocal / tzLocal (devices/easyiot/base)
    ('"easyiot_ir_recv_command" received command', "fz::", 'local::fz_tunnel_hex("last_received_command")'),
    ("if (msg.data.data[0] === 0x80 && msg.data.data[1] === 0) {", "fz::", "local::fz_sp1000_status()"),
    ("if (cmdLow === 0x03 && cmdHigh === 0x06) {", "fz::", "local::fz_radar_calibration()"),
    ('const isOccupied = typeof raw === "number" ? raw === 1 : !!raw;', "fz::", "local::fz_occupancy()"),
    ('throw new Error("There is no IR code to send");', "tz::", "local::tz_send_command()"),
    ("throw new Error(\"ac_power must be 'on' or 'off'\");", "tz::", "local::tz_ac_power()"),
    ('throw new Error("ac_temperature must be 16-32");', "tz::", "local::tz_ac_temperature()"),
    ("protocolUtils.acButtonMap.mode.buttonId", "tz::", "local::tz_ac_mode()"),
    ("protocolUtils.acButtonMap.wind_speed.buttonId", "tz::", "local::tz_ac_wind_speed()"),
    ("const brandMatch = brandStr.match(/^[a-zA-Z]+/);", "tz::", "local::tz_ac_kfid_offset()"),
    ("const playId = Buffer.from([value & 0xff, (value >> 8) & 0xff]);", "tz::", "local::tz_sp1000_play_voice()"),
    ("const volume = Buffer.from([value & 0xff]);", "tz::", "local::tz_sp1000_set_volume()"),
    ("const baudRateMap = {", "tz::", "local::tz_serial_config()"),
    ('throw new Error("detection_range must be a number");', "tz::", "local::tz_detection_range()"),
    ("pirOnly: 1,", "tz::", "local::tz_work_mode()"),
    ("pir_u2o_delay must be an integer", "tz::", 'local::tz_delay("pir_u2o_delay", 17)'),
    ("ultrasonic_o2u_delay must be an integer", "tz::", 'local::tz_delay("ultrasonic_o2u_delay", 32)'),
    ("ultrasonic_u2o_delay must be an integer", "tz::", 'local::tz_delay("ultrasonic_u2o_delay", 33)'),
    ("const frameHeader = Buffer.from([0x01, 0x06, 0x06, 0x4c]);", "tz::", "local::tz_auto_calibration()"),
    ('"PIN code must be a string"', "tz::", "local::tz_zl01_unlock()"),
    ('"PIN code must be an object"', "tz::", "local::tz_zl01_unlock_with_timeout()"),
    ("utcToDeviceLocal2000Seconds)(payload.start_time, 0)", "tz::", "local::tz_zl01_ephemeral_pin()"),
    ('"ephemeral_clear_pin_code requires an object with userid"', "tz::", "local::tz_zl01_clear_ephemeral_pin()"),
    (
        'await entity.command("closuresDoorLock", "clearAllEphemeralPins"',
        "tz::",
        "local::tz_zl01_clear_all_ephemeral_pins()",
    ),
    # atlantic.ts tzLocal (devices/atlantic_group/base)
    ('(0, node_assert_1.default)(typeof value === "boolean");', "tz::", "local::tz_quiet_fan()"),
    ("utils.validateValue(value, Object.keys(thermostatPositions));", "tz::", "local::tz_ac_louver_position()"),
    ('utils.validateValue(value, ["activity", "boost", "eco", "none"]);', "tz::", "local::tz_preset()"),
    ('utils.assertString(value, "swing_mode");', "tz::", "local::tz_swing_mode()"),
    # custom_devices_diy.ts fzLocal / tzLocal (devices/custom_devices_diy/base)
    (
        'const actionLookup = { 0: "release", 1: "single", 2: "double", 3: "tripple", 4: "hold" };',
        "fz::",
        "local::fz_ptvo_multistate_action()",
    ),
    (
        "[`button_mode_${channel}`]: utils.getKey(buttonModesList, switchType),",
        "fz::",
        "local::fz_zigusb_button_config()",
    ),
    ("data = utils.getFromLookup(value, buttonModesList);", "tz::", "local::tz_zigusb_button_config()"),
    (
        "[`switch_actions_${channel}`]: utils.getKey(switchActionsList, switchActions),",
        "fz::",
        "local::fz_zigdc_input_config()",
    ),
    ("data = utils.getFromLookup(value, switchActionsList);", "tz::", "local::tz_zigdc_input_config()"),
    ('const state = msg.data.onOff === 1 ? "OFF" : "ON";', "fz::", "local::fz_zigusb_on_off_invert()"),
    (
        'await entity.command("genOnOff", state === "off" ? "on" : "off", {}, utils.getOptions(meta.mapped, entity));',
        "tz::",
        "local::tz_zigusb_on_off_invert()",
    ),
    (
        "payload[`uptime_${name}`] = utils.precisionRound(msg.data.presentValue, 3);",
        "fz::",
        "local::fz_zigusb_analog_input()",
    ),
    ("const baseCh = addr === 41 ? 1 : 4;", "fz::", "local::fz_zigdc_ina3221()"),
    ("payload.uptime = msg.data.presentValue;", "fz::", "local::fz_zigdc_uptime()"),
    ("const value2 = Number.parseInt(value.toString(), 10);", "tz::", "local::tz_zigdc_interval()"),
    ("let data = msg.data.stateText; // ZclArray is only for write", "fz::", "local::fz_ptvo_switch_uart()"),
    ("const payload = { 14: { value, type: 0x42 } };", "tz::", "local::tz_ptvo_switch_uart()"),
    (
        'const writeValue = value === "ZERO" ? 0x00 : 0x01;',
        "tz::",
        '#{ key: ["calibrate"], convert_set: |key, value, meta| if js_truthy(value) { [zcl::write("genAnalogInput", 85, "single", if value == "ZERO" { 0 } else { 1 })] } else { [] }, convert_get: |key, meta| [zcl::read("genAnalogInput", ["presentValue"])] }',
    ),
    ("return { led: msg.data.onOff === 1 };", "fz::", "local::fz_cc2530_router_led()"),
    ("rssi: data.presentValue,", "fz::", "local::fz_cc2530_router_meta()"),
    (
        'await entity.command("genOnOff", "onWithTimedOff", { ctrlbits: 0, ontime: Math.round(value / 100), offwaittime: 0 });',
        "tz::",
        "local::tz_ptvo_switch_trigger()",
    ),
    ('cpu_temperature: utils.precisionRound(msg.data["41361"], 2),', "fz::", "local::fz_zigup()"),
    ('const lookup = { off: "lockDoor", on: "unlockDoor", toggle: "toggleDoor" };', "tz::", "local::tz_zigup_lock()"),
    ("const battery = (voltage - 2200) / 8;", "fz::", "local::fz_multi_zig_sw_battery()"),
    (
        'const actionLookup = { 0: "release", 1: "single", 2: "double", 3: "triple", 4: "hold" };',
        "fz::",
        "local::fz_multi_zig_sw_buttons()",
    ),
    (
        "return { [`switch_type_${channel}`]: (0, utils_1.getKey)(switchTypesList, switchType) };",
        "fz::",
        "local::fz_multi_zig_sw_config()",
    ),
    (
        "const data = (0, utils_1.getFromLookup)(value, switchTypesList);",
        "tz::",
        "local::tz_multi_zig_sw_switch_type()",
    ),
    ("payload[`brightness_${name}`] = msg.data.presentValue;", "fz::", "local::fz_ptvo_analog_input()"),
    (
        'await endpoint.read("genAnalogInput", ["presentValue", "description"]);',
        "tz::",
        "local::tz_ptvo_analog_input()",
    ),
    # sinope.ts HP6000ZB's own converters
    (
        'const modeLookup = { 0: "off", 3: "cool", 4: "heat", 6: "fan_only", 8: "dry" };',
        "fz::",
        '#{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"], convert: |msg, meta| { let d = msg.data; let result = #{}; if d.localTemp != () { result.local_temperature = js_parse_float(to_fixed(d.localTemp / 100.0, 1)); } if d.systemMode != () { let mode = switch d.systemMode { 0 => "off", 3 => "cool", 4 => "heat", 6 => "fan_only", 8 => "dry" }; if mode != () { result.system_mode = mode; } } if d.occupiedHeatingSetpoint != () || d.occupiedCoolingSetpoint != () { let v = if js_truthy(d.occupiedHeatingSetpoint) { d.occupiedHeatingSetpoint } else { d.occupiedCoolingSetpoint }; result.occupied_heating_setpoint = js_parse_float(to_fixed(js_number(v) / 100.0, 1)); } result } }',
    ),
    (
        'result.swing_mode = msg.data["610"] === 1 ? "ON" : "OFF";',
        "fz::",
        '#{ cluster: "manuSpecificSinope", types: ["attributeReport", "readResponse"], convert: |msg, meta| { let d = msg.data; let result = #{}; if d["610"] != () { result.swing_mode = if d["610"] == 1 { "ON" } else { "OFF" }; } if d["613"] != () { result.display_led = if d["613"] == 1 { "ON" } else { "OFF" }; } if d.currentSetpoint != () { result.occupied_heating_setpoint = js_parse_float(to_fixed(d.currentSetpoint / 100.0, 1)); } result } }',
    ),
    (
        'await entity.write("manuSpecificSinope", { currentSetpoint: temp }, { manufacturerCode: 0x119c });',
        "tz::",
        '#{ key: ["occupied_heating_setpoint"], convert_set: |key, value, meta| #{ actions: [zcl::write("manuSpecificSinope", "currentSetpoint", "int16", math_round(js_number(value) * 100), #{ manufacturer_code: 0x119c })], state: #{ occupied_heating_setpoint: value } } }',
    ),
    (
        'await entity.write("manuSpecificSinope", { 610: { value: val, type: 0x30 } }, { manufacturerCode: 0x119c });',
        "tz::",
        '#{ key: ["swing_mode"], convert_set: |key, value, meta| #{ actions: [zcl::write("manuSpecificSinope", 610, "enum8", if value == "ON" { 1 } else { 0 }, #{ manufacturer_code: 0x119c })], state: #{ swing_mode: value } } }',
    ),
    (
        'await entity.write("manuSpecificSinope", { 613: { value: val, type: 0x30 } }, { manufacturerCode: 0x119c });',
        "tz::",
        '#{ key: ["display_led"], convert_set: |key, value, meta| #{ actions: [zcl::write("manuSpecificSinope", 613, "enum8", if value == "ON" { 1 } else { 0 }, #{ manufacturer_code: 0x119c })], state: #{ display_led: value } } }',
    ),
    # sinope.ts fzLocal / tzLocal (devices/sinop/base)
    (
        'const rawCurrent = Number(msg.data.rmsCurrent ?? msg.endpoint.getClusterAttributeValue("haElectricalMeasurement", "rmsCurrent"));',
        "fz::",
        "local::fz_ouellet_electrical_measurement()",
    ),
    (
        "const current = msg.data.pIHeatingDemand === 0 ? 0 : rawCurrent / 100;",
        "fz::",
        "local::fz_ouellet_heating_demand()",
    ),
    (
        'await entity.read("haElectricalMeasurement", ["rmsVoltage", "rmsCurrent"]);\n            await entity.read("hvacThermostat", ["pIHeatingDemand"]);',
        "tz::",
        "local::tz_ouellet_electrical_measurements()",
    ),
    (
        'result.thermostat_occupancy = utils.getFromLookup(msg.data["1024"], occupancyLookup);',
        "fz::",
        "local::fz_thermostat()",
    ),
    ("result.gfci_status = utils.getFromLookup(msg.data.GFCiStatus, lookup);", "fz::", "local::fz_sinope()"),
    ("tamper: (zoneStatus & (1 << 2)) > 0,", "fz::", "local::fz_water_leak()"),
    ("const xMin = 110;", "fz::", "local::fz_tank_level()"),
    (
        'await entity.write("hvacThermostat", { sinopeOccupancy }, manuSinope);',
        "tz::",
        "local::tz_thermostat_occupancy()",
    ),
    (
        "const sinopeBacklight = utils.getKey(sinopeBacklightParam, value, value, Number);",
        "tz::",
        "local::tz_backlight_autodim()",
    ),
    ("sinopeMainCycleOutput: utils.getFromLookup(value, lookup)", "tz::", "local::tz_main_cycle_output()"),
    ("sinopeAuxCycleOutput: utils.getFromLookup(value, lookup)", "tz::", "local::tz_aux_cycle_output()"),
    (
        'await entity.write("manuSpecificSinope", { outdoorTempToDisplayTimeout: 10800 }, manuSinope);',
        "tz::",
        "local::tz_enable_outdoor_temperature()",
    ),
    ("secondScreenBehavior: utils.getFromLookup(value, lookup),", "tz::", "local::tz_second_display_mode()"),
    ("outdoorTempToDisplay: number * 100", "tz::", "local::tz_thermostat_outdoor_temperature()"),
    ("if (number >= 30 && number <= 64800) {", "tz::", "local::tz_outdoor_temperature_timeout()"),
    (
        "const thermostatTimezoneOffsetSec = thermostatDate.getTimezoneOffset() * 60;",
        "tz::",
        "local::tz_thermostat_time()",
    ),
    ('timeFormatToDisplay: utils.getFromLookup(value, { "24h": 0, "12h": 1 })', "tz::", "local::tz_time_format()"),
    ("floorControlMode: utils.getFromLookup(value, lookup),", "tz::", "local::tz_floor_control_mode()"),
    (
        'ambiantMaxHeatSetpointLimit: value === "off" ? -32768 : value * 100,',
        "tz::",
        "local::tz_ambiant_max_heat_setpoint()",
    ),
    (
        'floorMinHeatSetpointLimit: value === "off" ? -32768 : value * 100,',
        "tz::",
        "local::tz_floor_min_heat_setpoint()",
    ),
    (
        'floorMaxHeatSetpointLimit: value === "off" ? -32768 : value * 100,',
        "tz::",
        "local::tz_floor_max_heat_setpoint()",
    ),
    ("temperatureSensor: utils.getFromLookup(value, lookup),", "tz::", "local::tz_temperature_sensor()"),
    ('await entity.write("manuSpecificSinope", { connectedLoad: value });', "tz::", "local::tz_connected_load()"),
    (
        'await entity.write("manuSpecificSinope", { auxConnectedLoad: value });',
        "tz::",
        "local::tz_aux_connected_load()",
    ),
    ('await entity.write("manuSpecificSinope", { pumpProtection: 1 });', "tz::", "local::tz_pump_protection()"),
    ('await entity.write("manuSpecificSinope", { ledIntensityOn: number });', "tz::", "local::tz_led_intensity_on()"),
    ('await entity.write("manuSpecificSinope", { ledIntensityOff: number });', "tz::", "local::tz_led_intensity_off()"),
    (
        'await entity.write("manuSpecificSinope", { ledColorOn: valueHex });',
        "tz::",
        'local::tz_led_color("led_color_on", "ledColorOn")',
    ),
    (
        'await entity.write("manuSpecificSinope", { ledColorOff: valueHex });',
        "tz::",
        'local::tz_led_color("led_color_off", "ledColorOff")',
    ),
    (
        'await entity.write("manuSpecificSinope", { minimumBrightness: number });',
        "tz::",
        "local::tz_minimum_brightness()",
    ),
    ('await entity.write("manuSpecificSinope", { dimmerTimmer: number });', "tz::", "local::tz_timer_seconds()"),
    (
        'await entity.write("manuSpecificSinope", { keypadLockout: utils.getFromLookup(value, lookup) });',
        "tz::",
        "local::tz_keypad_lockout()",
    ),
    (
        'await entity.write("manuSpecificSinope", { drConfigWaterTempMin: value });',
        "tz::",
        "local::tz_low_water_temp_protection()",
    ),
    ('await entity.write("manuSpecificSinope", { ecoMode: defaultedValue * 10 });', "tz::", "local::tz_eco_mode()"),
    # last: stelpro's HT402 converter contains the same line (first match wins)
    # schneider_electric.ts S520619: running when the heating demand is 10 % or more
    (
        'result.running_state = msg.data.pIHeatingDemand >= 10 ? "heat" : "idle";',
        "fz::",
        '#{ cluster: "hvacThermostat", types: ' + REPORT + ", convert: |msg, meta| { "
        "let result = fz::thermostat().convert(msg, meta); "
        'if result != () && msg.data.pIHeatingDemand != () { result.running_state = if msg.data.pIHeatingDemand >= 10 { "heat" } else { "idle" }; } '
        "result } }",
    ),
]


# the `fzMetering` / `fzElectricalMeasurement` local to a herdsman file, recognised by their source
# (herdsman file, needle, function of devices/<vendor>/base/local.rhai): the meter extend gets
# `false` (no converter) and the script the local one in `from_zigbee`
METER_LOCAL = [
    (
        "bituo_technik.js",
        'getClusterAttributeValue("haElectricalMeasurement", "acPowerDivisor") || 1',
        "local::fz_electrical_measurement()",
    ),
    (
        "develco.js",
        'const divisor = 1000; // msg.endpoint.getClusterAttributeValue("seMetering", "divisor")',
        "local::fz_metering_emizb132()",
    ),
    ("develco.js", "Divisor for current depends on interface_mode", "local::fz_electrical_measurement_emizb132()"),
    ("datek.js", "Filter incorrect 0 energy values reported by the device", "local::fz_metering_datek()"),
    ("salus_controls.js", 'meta.device.dateCode === "20160120"', "local::fz_sp600_power()"),
]
