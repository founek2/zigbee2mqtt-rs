"""Hand translations of local converters of herdsman's device files, recognised by a needle in
their source (as emit.py's LOCAL): `(needle, "fz::" | "tz::", Rhai)`. A `local::` entry is a
function of the vendor's base module (devices/<vendor>/base/local.rhai); the script gets
`import "local";`. Take each translation from the converter's source in the dump and test it
against herdsman's JavaScript."""

REPORT = '["attributeReport", "readResponse"]'

LOCAL = [
    # acova.ts: fz.thermostat with Acova's system modes; ALCANTARA2 publishes no temperature
    ("result.system_mode = utils.getFromLookup(msg.data.systemMode, constants.acovaThermostatSystemModes)", "fz::",
     '#{ cluster: "hvacThermostat", types: ' + REPORT + ', convert: |msg, meta| { '
     'let result = fz::thermostat().convert(msg, meta); '
     'if result != () && msg.data.systemMode != () { result.system_mode = get_from_lookup(msg.data.systemMode, '
     '[["0", "off"], ["1", "heat"], ["3", "auto"], ["4", "away_or_vacation"]]); } '
     'if meta.model == "ALCANTARA2" { result.local_temperature = (); } result } }'),
    ("let systemMode = utils.getKey(constants.acovaThermostatSystemModes, value, undefined, Number);", "tz::",
     '#{ key: ["system_mode"], convert_set: |key, value, meta| { '
     'let mode = switch value { "off" => 0, "heat" => 1, "auto" => 3, "away_or_vacation" => 4 }; '
     'if mode == () { mode = switch value { "off" => 0, "auto" => 1, "cool" => 3, "heat" => 4, '
     '"emergency heating" => 5, "precooling" => 6, "fan_only" => 7, "dry" => 8, "Sleep" => 9, _ => value }; } '
     '#{ actions: [zcl::write("hvacThermostat", "systemMode", "enum8", mode)], state: #{ system_mode: value } } }, '
     'convert_get: |key, meta| [zcl::read("hvacThermostat", ["systemMode"])] }'),
    # bituo_technik.ts bituo_fz.total_power / bituo_fz.energy_phases (devices/bituo_technik/base)
    ('result[utils.postfixWithEndpointName("total_power", msg, model, meta)] = msg.data.totalActivePower;', "fz::",
     "local::fz_total_power()"),
    ('result[utils.postfixWithEndpointName("energy_phase_a", msg, model, meta)] = msg.data.currentTier1SummDelivered * factor;',
     "fz::", "local::fz_energy_phases()"),
    # ctm.ts: the group a switch controls
    ("result.group_id = data.groupId;", "fz::",
     '#{ cluster: "ctmGroupConfig", types: ' + REPORT + ', convert: |msg, meta| { '
     'let result = #{}; if msg.data.groupId != () { result.group_id = msg.data.groupId; } result } }'),
    # keen_home.ts: pressure from measuredValue, else attribute 32 in Pa
    ('const pressure = msg.data.measuredValue !== undefined ? msg.data.measuredValue : Number.parseFloat(msg.data["32"]) / 1000.0;',
     "fz::",
     '#{ cluster: "msPressureMeasurement", types: ' + REPORT + ', convert: |msg, meta| #{ pressure: '
     'if msg.data.measuredValue != () { msg.data.measuredValue } else { js_parse_float(msg.data["32"]) / 1000.0 } } }'),
    # centralite.ts 3156105: running states and control sequence of a heat pump, then fz.thermostat
    ("const useTranslation = !!options.heat_pump_mode;", "fz::",
     '#{ cluster: "hvacThermostat", types: ' + REPORT + ', convert: |msg, meta| { '
     'if js_truthy(meta.options.heat_pump_mode) && msg.data.runningState != () { '
     'msg.data.runningState = switch msg.data.runningState { 1 => 0, 5 => 4, 7 => 6, 13 => 9, _ => msg.data.runningState }; } '
     'if msg.data.ctrlSeqeOfOper == 6 { msg.data.ctrlSeqeOfOper = 4; } '
     'fz::thermostat().convert(msg, meta) } }'),

    # climax.ts KP-23EL-ZBS-ACE: the zone status bits of a keypad
    ("restore_reports: (zoneStatus & (1 << 5)) > 0,", "fz::",
     '#{ cluster: "ssIasZone", types: ["commandStatusChangeNotification"], convert: |msg, meta| { '
     'let z = msg.data.zonestatus; #{ tamper: (z & 4) > 0, battery_low: (z & 8) > 0, restore_reports: (z & 32) > 0 } } }'),
    # javis.ts: the user and source of an unlock in genBasic attribute 0x4200 (a string, its UTF-8
    # bytes), and `lock` published 2 s later
    ('const data = utf8FromStr(msg.data["16896"]);', "fz::",
     'extend(#{ from_zigbee: [#{ cluster: "genBasic", types: ["attributeReport"], convert: |msg, meta| { '
     'let data = js_string(msg.data["16896"]).to_blob(); let at = |i| if i < data.len() { data[i] } else { () }; '
     'let source = at.call(5); '
     '#{ action: "unlock", action_user: at.call(3), action_source: source, action_source_name: '
     'switch source { 0 => "pairing", 1 => "keypad", 2 => "rfid_card_unlock", 3 => "touch_unlock" } } } }], '
     'responders: [#{ cluster: "genBasic", types: ["attributeReport"], respond: |msg, meta| '
     '[zcl::cancel_timers("lock"), zcl::timer("lock", 2000, zcl::publish_state(#{ action: "lock", state: "LOCK" }))] }] })'),
    # leviton.ts DG3HL: its first level report after a mains cycle has transaction 1; restore
    # execute_if_off then
    ("// DG3HL does not announce after a mains cycle, but its first level report always uses TSN 1.", "fz::",
     'extend(#{ responders: [#{ cluster: "genLevelCtrl", types: ["attributeReport"], respond: |msg, meta| { '
     'let config = meta.state.level_config; '
     'if msg.data.currentLevel != () && msg.tsn == 1 && type_of(config) == "map" && config.execute_if_off == true { '
     '[zcl::write("genLevelCtrl", "options", "bitmap8", 1)] } else { [] } } }] })'),
    # multir.ts MIR-SR100: ssIasWd startWarning with its own defaults
    ("const strobeLevel = { low: 0, medium: 1, high: 2, very_high: 3 };", "tz::",
     '#{ key: ["warning"], convert_set: |key, value, meta| { '
     'let modes = [["stop", 0], ["burglar", 1], ["fire", 2], ["emergency", 3], ["police_panic", 4], ["fire_panic", 5], ["emergency_panic", 6]]; '
     'let levels = [["low", 0], ["medium", 1], ["high", 2], ["very_high", 3]]; '
     'let mode = if js_truthy(value.mode) { value.mode } else { "emergency" }; '
     'let level = if js_truthy(value.level) { value.level } else { "medium" }; '
     'let strobe = value.strobe == true || value.strobe == "true" || value.strobe == "ON"; '
     'let info = (get_from_lookup(mode, modes) << 4) + (if strobe { 4 } else { 0 }) + get_from_lookup(level, levels); '
     '#{ actions: [zcl::command("ssIasWd", "startWarning", #{ startwarninginfo: info, '
     'warningduration: if value.duration != () { value.duration } else { 10 }, '
     'strobedutycycle: if value.strobe_duty_cycle != () { value.strobe_duty_cycle * 10 } else { 0 }, '
     'strobelevel: if value.strobe_level != () { get_from_lookup(value.strobe_level, levels) } else { 2 } })], '
     'state: #{ warning: value } } } }'),
    # slacky_diy.ts: the model number of the device (genOnOffSwitchCfg 0xf002, enum8)
    ("const lookup = { model_0: 0, model_1: 1, model_2: 2, model_3: 3, model_4: 4, model_5: 5 };", "tz::",
     '#{ key: ["door_device_number", "switch_device_number"], convert_set: |key, value, meta| { '
     'let number = get_from_lookup(value, [["model_0", 0], ["model_1", 1], ["model_2", 2], ["model_3", 3], ["model_4", 4], ["model_5", 5]]); '
     'let state = #{}; state[key] = value; '
     '#{ actions: [zcl::write("genOnOffSwitchCfg", 0xf002, "enum8", number)], state: state } }, convert_get: |key, meta| [zcl::read("genOnOffSwitchCfg", [0xf002])] }'),
    # vesternet.ts: firmware 2.5.3_r20 reports the battery as 0..100
    ('const dontDividePercentage = meta.device.softwareBuildID === "2.5.3_r20";', "fz::",
     '#{ cluster: "genPowerCfg", types: ' + REPORT + ', convert: |msg, meta| { let payload = #{}; '
     'let p = msg.data.batteryPercentageRemaining; '
     'if p != () && p < 255 { payload.battery = precision_round(if meta.device.sw_build_id == "2.5.3_r20" { p } else { p / 2.0 }, 2); } '
     'payload } }'),
    # miele.ts KM6839: the zones of an induction hob (devices/miele/base)
    ("const zones = decodeZones(data, KM6839_ZONE_LAYOUT);", "fz::", "local::fz_km6839()"),
]
