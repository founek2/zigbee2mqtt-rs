// Sinopé's local converters (sinope.ts fzLocal / tzLocal): the thermostats' hvacThermostat
// attributes and the manuSpecificSinope cluster.

// `utils.getMetaValue(.., "sinopeAlternateBacklightAutoDim")`: the definitions with that meta
fn backlight_lookup(model) {
    if model == "TH1123ZB-G2" || model == "TH1124ZB-G2" {
        [["0", "on_demand"], ["1", "off"], ["2", "sensing"]]
    } else {
        [["0", "on_demand"], ["1", "sensing"], ["2", "off"]]
    }
}

fn cycle_lookup() {
    [["15", "15_sec"], ["300", "5_min"], ["600", "10_min"], ["900", "15_min"], ["1200", "20_min"],
     ["1800", "30_min"], ["65535", "off"]]
}

// `precisionRound(value, 2) / 100`
fn hundredths(value) { precision_round(value, 2) / 100.0 }

// fzLocal.ias_water_leak_alarm (RM3500ZB)
fn fz_water_leak() {
    #{ cluster: "ssIasZone", types: ["commandStatusChangeNotification", "attributeReport", "readResponse"],
       convert: |msg, meta| {
           let zone = if msg.data.zonestatus != () { msg.data.zonestatus } else { msg.data.zoneStatus };
           #{ water_leak: (zone & 1) > 0, tamper: (zone & 4) > 0 }
       } }
}

// fzLocal.thermostat
fn fz_thermostat() {
    #{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let d = msg.data;
           let result = #{};
           let occupancy = [["0", "unoccupied"], ["1", "occupied"]];
           if d["1024"] != () { result.thermostat_occupancy = get_from_lookup(d["1024"], occupancy); }
           if d.sinopeOccupancy != () { result.thermostat_occupancy = get_from_lookup(d.sinopeOccupancy, occupancy); }
           if d["1025"] != () { result.main_cycle_output = get_from_lookup(d["1025"], cycle_lookup()); }
           if d.sinopeMainCycleOutput != () {
               result.main_cycle_output = get_from_lookup(d.sinopeMainCycleOutput, cycle_lookup());
           }
           if d["1026"] != () { result.backlight_auto_dim = get_from_lookup(d["1026"], backlight_lookup(meta.model)); }
           if d.sinopeBacklight != () {
               result.backlight_auto_dim = get_from_lookup(d.sinopeBacklight, backlight_lookup(meta.model));
           }
           if d["1028"] != () { result.aux_cycle_output = get_from_lookup(d["1028"], cycle_lookup()); }
           if d.localTemp != () { result.local_temperature = hundredths(d.localTemp); }
           if d.localTemperatureCalibration != () {
               result.local_temperature_calibration = precision_round(d.localTemperatureCalibration, 2) / 10.0;
           }
           if d.outdoorTemp != () { result.outdoor_temperature = hundredths(d.outdoorTemp); }
           for k in [["occupiedHeatingSetpoint", "occupied_heating_setpoint"],
                     ["unoccupiedHeatingSetpoint", "unoccupied_heating_setpoint"],
                     ["occupiedCoolingSetpoint", "occupied_cooling_setpoint"],
                     ["unoccupiedCoolingSetpoint", "unoccupied_cooling_setpoint"]] {
               if d[k[0]] != () { result[k[1]] = hundredths(d[k[0]]); }
           }
           if d.ctrlSeqeOfOper != () {
               result.control_sequence_of_operation = get_from_lookup(d.ctrlSeqeOfOper,
                   [["0", "cooling_only"], ["1", "cooling_with_reheat"], ["2", "heating_only"], ["3", "heating_with_reheat"],
                    ["4", "cooling_and_heating_4-pipes"], ["5", "cooling_and_heating_4-pipes_with_reheat"]]);
           }
           if d.systemMode != () {
               result.system_mode = get_from_lookup(d.systemMode,
                   [["0", "off"], ["1", "auto"], ["3", "cool"], ["4", "heat"], ["5", "emergency_heating"],
                    ["6", "precooling"], ["7", "fan_only"], ["8", "dry"], ["9", "sleep"]]);
           }
           if d.pIHeatingDemand != () { result.pi_heating_demand = precision_round(d.pIHeatingDemand, 0); }
           for k in [["minHeatSetpointLimit", "min_heat_setpoint_limit"], ["maxHeatSetpointLimit", "max_heat_setpoint_limit"],
                     ["absMinHeatSetpointLimit", "abs_min_heat_setpoint_limit"],
                     ["absMaxHeatSetpointLimit", "abs_max_heat_setpoint_limit"]] {
               if d[k[0]] != () { result[k[1]] = hundredths(d[k[0]]); }
           }
           if d.pIHeatingDemand != () { result.running_state = if d.pIHeatingDemand >= 10 { "heat" } else { "idle" }; }
           result
       } }
}

// fzLocal.thermostat's read of floorTemperature and roomTemperature after each localTemp
// (TH1300ZB, TH1400ZB: they don't report them), failures only logged
fn floor_room_responder() {
    #{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"],
       respond: |msg, meta| {
           if msg.data.localTemp == () { return []; }
           [zcl::optional(zcl::read("manuSpecificSinope", ["floorTemperature", "roomTemperature"],
               #{ endpoint: msg.endpoint, manufacturer_code: 4508 }))]
       } }
}

// `x / 100`, "off" for -32768
fn limit_or_off(value) {
    let v = value / 100.0;
    if v == -327.68 { "off" } else { v }
}

// fzLocal.sinope (manuSpecificSinope)
fn fz_sinope() {
    #{ cluster: "manuSpecificSinope", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let d = msg.data;
           let result = #{};
           let off_on = [["0", "off"], ["1", "on"]];
           if d.GFCiStatus != () { result.gfci_status = get_from_lookup(d.GFCiStatus, off_on); }
           if d.floorLimitStatus != () { result.floor_limit_status = get_from_lookup(d.floorLimitStatus, off_on); }
           if d.secondScreenBehavior != () {
               result.second_display_mode = get_from_lookup(d.secondScreenBehavior,
                   [["0", "auto"], ["1", "setpoint"], ["2", "outdoor temp"]]);
           }
           if d.outdoorTempToDisplayTimeout != () {
               result.outdoor_temperature_timeout = d.outdoorTempToDisplayTimeout;
               result.enable_outdoor_temperature = if d.outdoorTempToDisplayTimeout == 12 { "OFF" } else { "ON" };
           }
           if d.outdoorTempToDisplay != () { result.thermostat_outdoor_temperature = hundredths(d.outdoorTempToDisplay); }
           if d.currentTimeToDisplay != () { result.current_time_to_display = d.currentTimeToDisplay; }
           if d.floorControlMode != () {
               result.floor_control_mode = get_from_lookup(d.floorControlMode, [["1", "ambiant"], ["2", "floor"]]);
           }
           if d.ambiantMaxHeatSetpointLimit != () { result.ambiant_max_heat_setpoint = limit_or_off(d.ambiantMaxHeatSetpointLimit); }
           if d.floorMinHeatSetpointLimit != () { result.floor_min_heat_setpoint = limit_or_off(d.floorMinHeatSetpointLimit); }
           if d.floorMaxHeatSetpointLimit != () { result.floor_max_heat_setpoint = limit_or_off(d.floorMaxHeatSetpointLimit); }
           if d.temperatureSensor != () {
               result.floor_temperature_sensor = get_from_lookup(d.temperatureSensor, [["0", "10k"], ["1", "12k"]]);
           }
           if d.floorTemperature != () { result.floor_temperature = hundredths(d.floorTemperature); }
           if d.roomTemperature != () { result.room_temperature = hundredths(d.roomTemperature); }
           if d.timeFormatToDisplay != () {
               result.time_format = get_from_lookup(d.timeFormatToDisplay, [["0", "24h"], ["1", "12h"]]);
           }
           if d.connectedLoad != () { result.connected_load = d.connectedLoad; }
           if d.auxConnectedLoad != () {
               result.aux_connected_load = if d.auxConnectedLoad == 65535 { "disabled" } else { d.auxConnectedLoad };
           }
           if d.pumpProtection != () { result.pump_protection = if d.pumpProtection == 1 { "ON" } else { "OFF" }; }
           if d.dimmerTimmer != () { result.timer_seconds = d.dimmerTimmer; }
           if d.ledIntensityOn != () { result.led_intensity_on = d.ledIntensityOn; }
           if d.ledIntensityOff != () { result.led_intensity_off = d.ledIntensityOff; }
           if d.minimumBrightness != () { result.minimum_brightness = d.minimumBrightness; }
           if d.actionReport != () {
               result.action = get_from_lookup(d.actionReport,
                   [["1", "up_clickdown"], ["2", "up_single"], ["3", "up_hold"], ["4", "up_double"],
                    ["17", "down_clickdown"], ["18", "down_single"], ["19", "down_hold"], ["20", "down_double"]]);
           }
           if d.keypadLockout != () { result.keypad_lockout = get_from_lookup(d.keypadLockout, [["0", "unlock"], ["1", "lock"]]); }
           if d.drConfigWaterTempMin != () { result.low_water_temp_protection = d.drConfigWaterTempMin; }
           if d.ecoMode != () { result.eco_mode = d.ecoMode / 10.0; }
           result
       } }
}

// fzLocal.tank_level (LM4110ZB): the gauge's angle as a percentage
fn fz_tank_level() {
    #{ cluster: "genAnalogInput", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let result = #{};
           if msg.data.presentValue != () {
               let x = msg.data.presentValue;
               if x == -1 {
                   result.tank_level = 0;
               } else {
                   if 46 <= x && x <= 70 { x = 46; }
                   if 0 <= x && x <= 46 { x = x + 360; }
                   let y = (x - 110) / (406.0 - 110.0);
                   result.tank_level = precision_round(y * 70.0 + 10.0, 2);
               }
           }
           result
       } }
}

// a setting of one attribute: `convertSet` writes `write(value)` (no write for `()`) and returns
// `state(value)` (no state for `()`) as `name`, `convertGet` reads it
fn setting(name, cluster, attribute, data_type, write, state) {
    #{ key: [name],
       convert_set: |key, value, meta| {
           let w = write.call(value);
           let s = state.call(value);
           let r = #{ actions: if w == () { [] } else { [zcl::write(cluster, attribute, data_type, w)] } };
           if s != () { r.state = #{}; r.state[name] = s; }
           r
       },
       convert_get: |key, meta| [zcl::read(cluster, [attribute])] }
}

// a setting whose value is one of `lookup`'s names (`utils.getFromLookup`)
fn lookup_setting(name, cluster, attribute, data_type, lookup) {
    setting(name, cluster, attribute, data_type, |v| get_from_lookup(v, lookup), |v| v)
}

// a number written when it is within [min, max], published in any case (`utils.toNumber`)
fn number_setting(name, attribute, data_type, min, max) {
    setting(name, "manuSpecificSinope", attribute, data_type,
        |v| { let n = to_number(v); if n >= min && n <= max { n } else { () } },
        |v| to_number(v))
}

// `utils.getKey(lookup, value, value, Number)`: the number of a name, else the value itself
fn key_of(lookup, value) {
    for pair in lookup { if pair[1] == value { return parse_int(pair[0]); } }
    value
}

fn tz_thermostat_occupancy() {
    setting("thermostat_occupancy", "hvacThermostat", "sinopeOccupancy", "enum8",
        |v| key_of([["0", "unoccupied"], ["1", "occupied"]], v), |v| v)
}

fn tz_backlight_autodim() {
    #{ key: ["backlight_auto_dim"],
       convert_set: |key, value, meta| #{
           actions: [zcl::write("hvacThermostat", "sinopeBacklight", "enum8", key_of(backlight_lookup(meta.model), value))],
           state: #{ backlight_auto_dim: value } },
       convert_get: |key, meta| [zcl::read("hvacThermostat", ["sinopeBacklight"])] }
}

fn tz_main_cycle_output() {
    lookup_setting("main_cycle_output", "hvacThermostat", "sinopeMainCycleOutput", "uint16",
        [["15_sec", 15], ["5_min", 300], ["10_min", 600], ["15_min", 900], ["20_min", 1200], ["30_min", 1800]])
}

fn tz_aux_cycle_output() {
    lookup_setting("aux_cycle_output", "hvacThermostat", "sinopeAuxCycleOutput", "uint16",
        [["off", 65535], ["15_sec", 15], ["5_min", 300], ["10_min", 600], ["15_min", 900], ["20_min", 1200], ["30_min", 1800]])
}

// DEPRECATED in herdsman: the outdoor temperature's timeout, 12 s to disable it
fn tz_enable_outdoor_temperature() {
    setting("enable_outdoor_temperature", "manuSpecificSinope", "outdoorTempToDisplayTimeout", "uint16",
        |v| { assert_string(v); switch v.to_lower() { "on" => 10800, "off" => 12, _ => () } }, |v| v)
}

fn tz_second_display_mode() {
    lookup_setting("second_display_mode", "manuSpecificSinope", "secondScreenBehavior", "enum8",
        [["auto", 0], ["setpoint", 1], ["outdoor temp", 2]])
}

fn tz_thermostat_outdoor_temperature() {
    setting("thermostat_outdoor_temperature", "manuSpecificSinope", "outdoorTempToDisplay", "int16",
        |v| { let n = to_number(v); if n >= -99.5 && n <= 99.5 { n * 100 } else { () } }, |v| to_number(v))
}

// nothing is published for a timeout out of range
fn tz_outdoor_temperature_timeout() {
    setting("outdoor_temperature_timeout", "manuSpecificSinope", "outdoorTempToDisplayTimeout", "uint16",
        |v| { let n = to_number(v); if n >= 30 && n <= 64800 { n } else { () } },
        |v| { let n = to_number(v); if n >= 30 && n <= 64800 { n } else { () } })
}

// the time on the display: the local time in seconds since 2000 for "", else the value given
fn tz_thermostat_time() {
    #{ key: ["thermostat_time"],
       convert_set: |key, value, meta| {
           if value == "" {
               [zcl::write_local_time("manuSpecificSinope", "currentTimeToDisplay", "uint32", #{})]
           } else {
               [zcl::write("manuSpecificSinope", "currentTimeToDisplay", "uint32", value)]
           }
       } }
}

fn tz_time_format() {
    lookup_setting("time_format", "manuSpecificSinope", "timeFormatToDisplay", "enum8", [["24h", 0], ["12h", 1]])
}

// a lower-cased name of `lookup`, written when it is one; other values than strings are ignored
fn name_setting(name, attribute, lookup) {
    #{ key: [name],
       convert_set: |key, value, meta| {
           if type_of(value) != "string" { return (); }
           let lower = value.to_lower();
           let n = key_of(lookup, lower);
           let r = #{ actions: if type_of(n) == "i64" { [zcl::write("manuSpecificSinope", attribute, "enum8", n)] } else { [] } };
           r.state = #{};
           r.state[name] = lower;
           r
       },
       convert_get: |key, meta| [zcl::read("manuSpecificSinope", [attribute])] }
}

fn tz_floor_control_mode() { name_setting("floor_control_mode", "floorControlMode", [["1", "ambiant"], ["2", "floor"]]) }

fn tz_temperature_sensor() { name_setting("floor_temperature_sensor", "temperatureSensor", [["0", "10k"], ["1", "12k"]]) }

// a heat setpoint limit within [min, max] or "off" (-32768); anything else is ignored
fn limit_setting(name, attribute, min, max) {
    let valid = |v| { let n = js_number(v); (n >= min && n <= max) || v == "off" };
    setting(name, "manuSpecificSinope", attribute, "int16",
        |v| if valid.call(v) { if v == "off" { -32768 } else { js_number(v) * 100 } } else { () },
        |v| if valid.call(v) { v } else { () })
}

fn tz_ambiant_max_heat_setpoint() { limit_setting("ambiant_max_heat_setpoint", "ambiantMaxHeatSetpointLimit", 5, 36) }

fn tz_floor_min_heat_setpoint() { limit_setting("floor_min_heat_setpoint", "floorMinHeatSetpointLimit", 5, 34) }

fn tz_floor_max_heat_setpoint() { limit_setting("floor_max_heat_setpoint", "floorMaxHeatSetpointLimit", 7, 36) }

// a value written as it is
fn raw_setting(name, attribute, data_type) {
    setting(name, "manuSpecificSinope", attribute, data_type, |v| v, |v| v)
}

fn tz_connected_load() { raw_setting("connected_load", "connectedLoad", "uint16") }

fn tz_aux_connected_load() { raw_setting("aux_connected_load", "auxConnectedLoad", "uint16") }

fn tz_low_water_temp_protection() { raw_setting("low_water_temp_protection", "drConfigWaterTempMin", "uint8") }

fn tz_pump_protection() {
    setting("pump_protection", "manuSpecificSinope", "pumpProtection", "uint8",
        |v| { assert_string(v); switch v.to_lower() { "on" => 1, "off" => 255, _ => () } }, |v| v)
}

fn tz_led_intensity_on() { number_setting("led_intensity_on", "ledIntensityOn", "uint8", 0, 100) }

fn tz_led_intensity_off() { number_setting("led_intensity_off", "ledIntensityOff", "uint8", 0, 100) }

fn tz_timer_seconds() { number_setting("timer_seconds", "dimmerTimmer", "uint32", 0, 65535) }

// herdsman publishes it as `minimumBrightness`
fn tz_minimum_brightness() {
    let r = number_setting("minimumBrightness", "minimumBrightness", "uint16", 0, 3000);
    r.key = ["minimum_brightness"];
    r
}

// `{r, g, b}` as BBGGRR, each 0 when out of range; nothing published
fn tz_led_color(name, attribute) {
    #{ key: [name],
       convert_set: |key, value, meta| {
           let c = |x| { let n = js_number(x); if n >= 0 && n <= 255 { x } else { 0 } };
           [zcl::write("manuSpecificSinope", attribute, "uint24", c.call(value.r) + c.call(value.g) * 256 + c.call(value.b) * 65536)]
       } }
}

fn tz_keypad_lockout() {
    lookup_setting("keypad_lockout", "manuSpecificSinope", "keypadLockout", "enum8", [["unlock", 0], ["lock", 1]])
}

// `value ?? -12.8` in tenths
fn tz_eco_mode() {
    setting("eco_mode", "manuSpecificSinope", "ecoMode", "int8",
        |v| (if v == () { -12.8 } else { v }) * 10, |v| if v == () { -12.8 } else { v })
}

// `Number(v)`, finite (`Number.isFinite`), else ()
fn finite(v) {
    let n = js_number(v);
    if n.is_nan || n.is_infinite { () } else { n }
}

// the current (0 without heating demand) and the power of the voltage and the raw current
fn ouellet_load(result, voltage, raw_current, idle) {
    if raw_current != () && raw_current >= 0 {
        let current = if idle { 0 } else { raw_current / 100.0 };
        result.current = precision_round(current, 2);
        if voltage != () && voltage > 0 { result.power = math_round(voltage * current); }
    }
    result
}

// fzLocal.ouellet_electrical_measurement (OTH3600-GA-ZB)
fn fz_ouellet_electrical_measurement() {
    #{ cluster: "haElectricalMeasurement", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let cached = |a| cluster_attribute_value(msg, "haElectricalMeasurement", a);
           let voltage = finite(if msg.data.rmsVoltage != () { msg.data.rmsVoltage } else { cached.call("rmsVoltage") });
           let raw_current = finite(if msg.data.rmsCurrent != () { msg.data.rmsCurrent } else { cached.call("rmsCurrent") });
           let demand = finite(cluster_attribute_value(msg, "hvacThermostat", "pIHeatingDemand"));
           let result = #{};
           if voltage != () && voltage > 0 { result.voltage = precision_round(voltage, 1); }
           ouellet_load(result, voltage, raw_current, demand == 0)
       } }
}

// fzLocal.ouellet_heating_demand (OTH3600-GA-ZB)
fn fz_ouellet_heating_demand() {
    #{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let demand = msg.data.pIHeatingDemand;
           if demand == () { return #{}; }
           let voltage = finite(cluster_attribute_value(msg, "haElectricalMeasurement", "rmsVoltage"));
           let raw_current = finite(cluster_attribute_value(msg, "haElectricalMeasurement", "rmsCurrent"));
           ouellet_load(#{ running_state: if demand >= 10 { "heat" } else { "idle" } }, voltage, raw_current, demand == 0)
       } }
}

// tzLocal.ouellet_electrical_measurements: reads only
fn tz_ouellet_electrical_measurements() {
    #{ key: ["voltage", "current", "power", "running_state"],
       convert_get: |key, meta| [zcl::read("haElectricalMeasurement", ["rmsVoltage", "rmsCurrent"]),
                                 zcl::read("hvacThermostat", ["pIHeatingDemand"])] }
}
