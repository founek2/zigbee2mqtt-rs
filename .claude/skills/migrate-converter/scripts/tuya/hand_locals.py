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
]
