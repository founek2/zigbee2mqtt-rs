// The THERM_SLACKY_DIY_R0x thermostats (Tuya floor heating thermostats with custom firmware) of
// herdsman's src/devices/slacky_diy.ts: `localFromZigbeeThermostat`, `localToZigbeeThermostat`
// and `configureCommon`. They differ in their exposes and in what `model` ("R01", ..) changes
// below. Scripts use it with `import "thermostat";`.

const REPORT = ["attributeReport", "readResponse"];

// Models with the dead band in tenths of a degree, as `hysteresis_temperature`
fn has_hysteresis(model) { model in ["R06", "R09", "R0B", "R0D"] }

fn sensors(model) {
    if model == "R0B" { [["Inner (IN)", 0], ["Outer (OU)", 1]] }
    else { [["Inner (IN)", 0], ["All (AL)", 1], ["Outer (OU)", 2]] }
}

// The name of a received value (`utils.getFromLookup(value, {0: "..", ..})`)
fn name_of(value, names) {
    let lookup = #{};
    for entry in names { lookup[entry[1].to_string()] = entry[0]; }
    get_from_lookup(value, lookup)
}

fn cluster() {
    custom_cluster("hvacThermostat", 513, #{
        "localTemperatureCalibration": #{ id: 16, type: 40, write: true, max: 255 },
        "minSetpointDeadBand": #{ id: 25, type: 40, write: true, max: 255 },
    })
}

// fzLocal.thermostat_custom_fw
fn fz_custom_fw(model) {
    #{ cluster: "hvacThermostat", types: global::REPORT,
       convert: |msg, meta| {
           let data = msg.data;
           let get = |id| data[id.to_string()];
           let result = #{};
           let on_off = |id, property, on, off| {
               let v = data[id.to_string()];
               if v == () { #{} } else {
                   let r = #{};
                   r[property] = if v == 1 { on } else { off };
                   r
               }
           };
           let scaled = |id, property, divisor| {
               let v = data[id.to_string()];
               if v == () { #{} } else {
                   let r = #{};
                   r[property] = v / divisor;
                   r
               }
           };
           let sensor = get.call(0xf000);
           if sensor != () { result.sensor = name_of(sensor, sensors(model)); }
           if data.minSetpointDeadBand != () {
               if has_hysteresis(model) { result.hysteresis_temperature = data.minSetpointDeadBand / 10.0; }
               else { result.deadzone_temperature = data.minSetpointDeadBand; }
           }
           result += scaled.call(0xf001, "frost_protect", 100.0);
           result += scaled.call(0xf002, "heat_protect", 100.0);
           result += on_off.call(0xf003, "eco_mode", "On", "Off");
           result += scaled.call(0xf00b, "eco_mode_cool_temperature", 100.0);
           result += scaled.call(0xf004, "eco_mode_heat_temperature", 100.0);
           result += on_off.call(0xf005, "frost_protect_on_off", "On", "Off");
           let level = get.call(0xf009);
           if level != () {
               if model == "R0B" { result.screen_sleep_mode = name_of(level, sleep_modes()); }
               else { result.brightness_level = name_of(level, brightness_levels()); }
           }
           let sleep_time = get.call(0xf00f);
           if sleep_time != () && model == "R0D" { result.screen_sleep_time = name_of(sleep_time, sleep_times()); }
           result += on_off.call(0xf010, "led_indicator", "On", "Off");
           result += on_off.call(0xf008, "sound", "On", "Off");
           result += on_off.call(0xf00a, "relay_type", "NO", "NC");
           result += on_off.call(0xf00d, "mode_child_lock", "all", "partial");
           let schedule = get.call(0xf007);
           if schedule != () {
               result.schedule_mode = name_of(schedule, [["Off", 0], ["5+2", 1], ["6+1", 2], ["7", 3]]);
           }
           result += scaled.call(0xf00c, "external_temperature_calibration", 10.0);
           result
       } }
}

fn brightness_levels() { [["Off", 0], ["Low", 1], ["Medium", 2], ["High", 3]] }
fn sleep_modes() { [["Off", 0], ["Dim", 1], ["On", 2]] }
fn sleep_times() { [["10s", 0], ["20s", 1], ["30s", 2], ["40s", 3], ["50s", 4], ["60s", 5]] }

// fzLocal.thermostat_schedule: the transitions as text, for each day of the bitmap
fn fz_schedule() {
    #{ cluster: "hvacThermostat", types: ["commandSetWeeklySchedule", "commandGetWeeklyScheduleRsp"],
       convert: |msg, meta| {
           let schedule = "";
           for t in msg.data.transitions {
               let time = t.transitionTime;
               if schedule != "" { schedule += " "; }
               // `undefined / 100.0` of a transition without it
               let heat = if t.heatSetpoint == () { "NaN" } else { js_string(t.heatSetpoint / 100.0) };
               schedule += `${js_string(time / 60).pad_start(2, "0")}:${js_string(time % 60).pad_start(2, "0")}/${heat}°C`;
           }
           let result = #{};
           let days = ["sunday", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday"];
           for (day, i) in days {
               if (msg.data.dayofweek & (1 << i)) != 0 { result[`schedule_${day}`] = schedule; }
           }
           result
       } }
}

fn from_zigbee(model) {
    [
        fz::humidity(),
        fz::thermostat(),
        fz::fan(),
        namron::fz_hvac_user_interface(),
        fz::thermostat_weekly_schedule(),
        fz_custom_fw(model),
        fz_schedule(),
        // fzLocal.display_brightness
        #{ cluster: "genLevelCtrl", types: global::REPORT,
           convert: |msg, meta| {
               let result = #{};
               if msg.data.currentLevel != () { result[`brightness_${msg.endpoint_name}`] = msg.data.currentLevel; }
               result
           } },
        // fzLocal.fancontrol_control
        #{ cluster: "hvacFanCtrl", types: global::REPORT,
           convert: |msg, meta| {
               let v = msg.data["61440"];
               if v == () { #{} } else { #{ fan_control: if v == 1 { "On" } else { "Off" } } }
           } },
        // fzLocal.thermostat_humidity_offset
        #{ cluster: "msRelativeHumidity", types: global::REPORT,
           convert: |msg, meta| {
               let v = msg.data["61445"];
               if v == () { #{} } else { #{ humidity_offset: v / 100.0 } }
           } },
    ]
}

// A toZigbee writing one attribute: `encode` makes the written value. With `delay`, herdsman's
// `readAfterWriteTime: 250` reads it back. (`on_cluster`: a closure can't capture a variable named
// like a function, here `cluster`.)
fn attribute(on_cluster, key, id, type_, encode, delay) {
    let get = zcl::read(on_cluster, [id]);
    #{ key: [key],
       convert_set: |k, value, meta| {
           let actions = [zcl::write(on_cluster, id, type_, encode.call(value))];
           if delay { actions.push(zcl::delayed(250, get)); }
           let state = #{};
           state[k] = value;
           #{ actions: actions, state: state }
       },
       convert_get: |k, meta| [get] }
}

// Whole degrees (`Number(Math.round(value)) * scale`)
fn degrees(key, id, scale, type_) {
    attribute("hvacThermostat", key, id, type_, |v| { assert_number(v); math_round(v) * scale }, true)
}

// `Number(value === on)`
fn flag(key, id, type_, on) {
    attribute("hvacThermostat", key, id, type_, |v| if v == on { 1 } else { 0 }, true)
}

fn lookup(key, id, values, delay) {
    attribute("hvacThermostat", key, id, "enum8", |v| get_from_lookup(v, values), delay)
}

// `minSetpointDeadBand`, published as `state_key`
fn dead_band(key, state_key, encode) {
    let get = zcl::read("hvacThermostat", ["minSetpointDeadBand"]);
    #{ key: [key],
       convert_set: |k, value, meta| {
           assert_number(value);
           let state = #{};
           state[state_key] = value;
           #{ actions: [zcl::write("hvacThermostat", [["minSetpointDeadBand", encode.call(value)]]), zcl::delayed(250, get)],
              state: state }
       },
       convert_get: |k, meta| [get] }
}

fn to_zigbee(model) {
    let manufacturers = [];
    for i in 0..14 { manufacturers.push([`R0${"0123456789ABCD"[i]}`, i]); }
    [
        tz::thermostat_local_temperature(),
        tz::thermostat_outdoor_temperature(),
        tz::thermostat_system_mode(),
        tz::thermostat_occupied_heating_setpoint(),
        tz::thermostat_running_state(),
        tz::thermostat_local_temperature_calibration(),
        tz::thermostat_min_heat_setpoint_limit(),
        tz::thermostat_max_heat_setpoint_limit(),
        tz::thermostat_programming_operation_mode(),
        namron::tz_thermostat_child_lock(),
        tz::thermostat_weekly_schedule(),
        tz::fan_mode(),
        // tzLocal.display_brightness: the endpoint is the day's or the night's
        #{ key: ["brightness", "brightness_day", "brightness_night"], options: [e::transition()],
           convert_set: |key, value, meta| #{
               actions: [zcl::command("genLevelCtrl", "moveToLevel", #{ level: value, transtime: 0, optionsMask: 0, optionsOverride: 0 })],
               state: #{ brightness: value } },
           convert_get: |key, meta| [zcl::read("genLevelCtrl", ["currentLevel"])] },
        lookup("sensor", 0xf000, sensors(model), true),
        // herdsman publishes the attribute's name, not `deadzone_temperature` (the read back does)
        dead_band("deadzone_temperature", "minSetpointDeadBand", |v| math_round(v)),
        dead_band("hysteresis_temperature", "hysteresis_temperature", |v| v * 10.0),
        // tzLocal.thermostat_setpoint_raise_lower: in single precision, so 0.7 °C is sent as 6
        #{ key: ["setpoint_raise_lower"],
           convert_set: |key, value, meta| {
               assert_number(value);
               #{ actions: [zcl::command("hvacThermostat", "setpointRaiseLower", #{ mode: 0, amount: math_fround(value) * 10.0 })],
                  state: #{ setpoint_raise_lower: value } }
           } },
        degrees("frost_protect", 0xf001, 100.0, "int16"),
        degrees("heat_protect", 0xf002, 100.0, "int16"),
        flag("eco_mode", 0xf003, "enum8", "On"),
        degrees("eco_mode_cool_temperature", 0xf00b, 100.0, "int16"),
        degrees("eco_mode_heat_temperature", 0xf004, 100.0, "int16"),
        flag("frost_protect_on_off", 0xf005, "bool", "On"),
        lookup("brightness_level", 0xf009, brightness_levels(), false),
        lookup("screen_sleep_mode", 0xf009, sleep_modes(), false),
        lookup("screen_sleep_time", 0xf00f, sleep_times(), false),
        flag("led_indicator", 0xf010, "bool", "On"),
        flag("sound", 0xf008, "bool", "On"),
        flag("relay_type", 0xf00a, "bool", "NO"),
        lookup("schedule_mode", 0xf007, [["7", 3], ["off", 0], ["5+2", 1], ["6+1", 2]], false),
        #{ key: ["settings_reset"],
           convert_set: |key, value, meta| #{
               actions: [zcl::write("hvacThermostat", 0xf006, "bool", if value == "Default" { 1 } else { 0 })],
               state: #{ settings_reset: value } } },
        degrees("external_temperature_calibration", 0xf00c, 10.0, "int8"),
        flag("mode_child_lock", 0xf00d, "bool", "all"),
        lookup("manuf_name", 0xf00e, manufacturers, false),
        attribute("hvacFanCtrl", "fan_control", 0xf000, "bool", |v| if v == "On" { 1 } else { 0 }, true),
        attribute("msRelativeHumidity", "humidity_offset", 0xf005, "int16",
                  |v| { assert_number(v); math_round(v) * 100.0 }, true),
    ]
}

// Reporting of an attribute (a name, or an ID with its type) of endpoint 1 on every change
fn report(cluster, attribute) { zcl::report(cluster, attribute, 0, 3600, 0, #{ endpoint: 1 }) }
fn report_id(id, type_) { report("hvacThermostat", #{ id: id, type: type_ }) }

// configureCommon
fn configure(model) {
    let one = #{ endpoint: 1 };
    let two = #{ endpoint: 2 };
    let result = [
        zcl::read("hvacUserInterfaceCfg", ["keypadLockout"], one),
        zcl::read("genLevelCtrl", ["currentLevel"], one),
        zcl::read("genLevelCtrl", ["currentLevel"], two),
    ];
    for a in ["localTemp", "outdoorTemp", "absMinHeatSetpointLimit", "absMaxHeatSetpointLimit",
              "minHeatSetpointLimit", "maxHeatSetpointLimit", "localTemperatureCalibration",
              "occupiedHeatingSetpoint", "programingOperMode", "systemMode", "runningState",
              "minSetpointDeadBand", 0xf000, 0xf001, 0xf002, 0xf003, 0xf00b, 0xf004, 0xf005,
              0xf007, 0xf008, 0xf009, 0xf00a, 0xf00c] {
        result.push(zcl::read("hvacThermostat", [a], one));
    }
    if model == "R09" { result.push(zcl::read("hvacThermostat", [0xf00d], one)); }
    result += [
        zcl::read("hvacFanCtrl", ["fanMode"], one),
        zcl::read("hvacFanCtrl", [0xf000], one),
        zcl::bind("hvacThermostat", one),
        zcl::bind("hvacUserInterfaceCfg", one),
        zcl::bind("hvacFanCtrl", one),
    ];
    if model == "R0C" {
        result += [
            zcl::bind("msRelativeHumidity", one),
            zcl::read("msRelativeHumidity", ["measuredValue"], one),
            zcl::read("msRelativeHumidity", [0xf005], one),
            zcl::report("msRelativeHumidity", #{ id: 0, type: "uint16" }, 10, 3600, 10, one),
            report("msRelativeHumidity", #{ id: 0xf005, type: "int16" }),
        ];
    }
    if model in ["R03", "R04", "R09", "R0C"] {
        let level = #{ id: 0, type: "uint8" };
        result += [zcl::bind("genLevelCtrl", one), report("genLevelCtrl", level)];
        if model in ["R03", "R09"] {
            result += [zcl::bind("genLevelCtrl", two), zcl::report("genLevelCtrl", level, 0, 3600, 0, two)];
        }
    }
    for a in ["localTemp", "occupiedHeatingSetpoint", "runningState", "systemMode", "localTemperatureCalibration"] {
        result.push(report("hvacThermostat", a));
    }
    result += [
        report("hvacUserInterfaceCfg", "keypadLockout"),
        report("hvacThermostat", "programingOperMode"),
        report_id(0xf000, "enum8"),
        report_id(0x0019, "int8"),
        report_id(0x0015, "int16"),
        report_id(0x0016, "int16"),
    ];
    if !(model in ["R01", "R06", "R0B"]) { result.push(report_id(0x0001, "int16")); }
    result += [report_id(0xf001, "int16"), report_id(0xf002, "int16")];
    if model in ["R03", "R04", "R07", "R0C"] {
        result += [report_id(0xf003, "enum8"), report_id(0xf004, "int16")];
        if model == "R07" {
            result += [
                report_id(0xf00b, "int16"),
                report("hvacFanCtrl", #{ id: 0xf000, type: "bool" }),
                report("hvacFanCtrl", "fanMode"),
            ];
        }
    }
    if model == "R06" {
        result += [report_id(0xf005, "bool"), report_id(0xf008, "bool"), report_id(0xf00a, "bool"),
                   report_id(0xf009, "enum8"), report_id(0xf007, "enum8")];
    }
    if model == "R09" { result.push(report_id(0xf00a, "bool")); }
    if model in ["R08", "R09"] { result += [report_id(0xf003, "enum8"), report_id(0xf00c, "int8")]; }
    result
}
