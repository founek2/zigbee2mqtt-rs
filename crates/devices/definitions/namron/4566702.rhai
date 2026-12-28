// Namron 4566702 — Zigbee Edge Thermostat (also 4566703, 4512783, 4512784)
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4566702"): the
// edge* helpers, fzEdge and tzEdge of the "Namron Zigbee Edge Thermostat" section.

const ON_OFF = [["OFF", 0], ["ON", 1]];
const SENSOR_MODES = ["air", "floor", "air_floor", "external", "external_floor", "floor_percent", "regulator"];
const SCREEN_ON_TIMES = ["always_on", "10s", "30s", "60s"];
const FAULT_NAMES = ["er0", "zigbee_error", "bluetooth_error", "internal_sensor_error", "floor_sensor_error",
    "external_sensor_error", "overheat_error", "overload_error"];

// edgeOnOffReverseLookup[String(value)] ?? String(value)
fn on_off_name(value) {
    if value == 0 { "OFF" } else if value == 1 { "ON" } else { js_string(value) }
}

// a lookup by position, else String(value)
fn name_at(names, value) {
    if type_of(value) == "i64" && value >= 0 && value < names.len() { names[value] } else { js_string(value) }
}

// edgeLocalTime: Unix seconds of the local wall-clock time
fn local_time() {
    math_round(date_now() / 1000.0 - timezone_offset() * 60)
}

// edgeDateDecode: days since 1970-01-01 as YYYY-MM-DD, null for 0
fn date_decode(value) {
    if !js_truthy(value) { return (); }
    date_iso(value * 86400000.0).sub_string(0, 10)
}

// Date.UTC(year, month - 1, day) / 86400000 (two digit years are 19xx); a month outside 1..12
// never survives the round trip of date_encode, so it gives ()
fn days_utc(y, m, d) {
    if m < 1 || m > 12 { return (); }
    if y >= 0 && y <= 99 { y += 1900; }
    let yy = if m <= 2 { y - 1 } else { y };
    let era = (if yy >= 0 { yy } else { yy - 399 }) / 400;
    let yoe = yy - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
}

// edgeDateEncode: YYYY-MM-DD as days since 1970-01-01
fn date_encode(value) {
    let text = js_string(value);
    let parts = text.split("-");
    let invalid = `Invalid date: ${text}. Use YYYY-MM-DD format, e.g. 2026-06-05.`;
    if parts.len() < 3 { throw invalid; }
    let n = parts.map(|p| js_number(p));
    for i in 0..3 {
        if n[i].is_nan || n[i].is_infinite || n[i] != n[i].floor() { throw invalid; }
    }
    let days = days_utc(n[0].to_int(), n[1].to_int(), n[2].to_int());
    if days == () || text.len() != 10 || date_decode(days) != value { throw invalid; }
    days
}

fn thermostat_mode(frost, vacation_mode, sensor_mode, prog_op_mode, countdown_set) {
    if frost == "ON" { return "frost"; }
    if vacation_mode == "ON" { return "holiday"; }
    if sensor_mode == "regulator" { return "regulator"; }
    if countdown_set > 0 { return "countdown"; }
    if prog_op_mode == "schedule" { return "schedule"; }
    if prog_op_mode == "eco" { return "eco"; }
    "manual"
}

// programingOperMode is a bitmap: bit 0 = schedule, bit 2 = eco
fn programming_operation_mode(value) {
    if (value & 0x04) != 0 { "eco" } else if (value & 0x01) != 0 { "schedule" } else { "setpoint" }
}

// runningState is a bitmap: 258 while cooling
fn running_state(value) {
    if (value & 0x01) != 0 { "heat" } else if (value & 0x02) != 0 { "cool" } else { "idle" }
}

fn celsius_to_fahrenheit(value) {
    math_round((value * 9.0 / 5.0 + 32) * 10) / 10.0
}

fn fahrenheit_to_celsius(value) {
    math_round(((value / 100.0 - 32) * 5.0 / 9.0) * 10) / 10.0
}

// edgeWeekProgramSchedule: 8 entries of [hour][minute][temperature x10]
fn week_program_schedule(bytes, fahrenheit) {
    let entries = [];
    let i = 0;
    while i + 3 < bytes.len() {
        let raw = (((bytes[i + 2] & 0x0f) << 8) | bytes[i + 3]) / 10.0;
        let temperature = if fahrenheit { math_round(((raw - 32) * 5.0) / 9.0 / 0.5) * 0.5 } else { raw };
        entries.push(`${js_string(bytes[i]).pad_start(2, "0")}:${js_string(bytes[i + 1]).pad_start(2, "0")} ${js_string(temperature)}`);
        i += 4;
    }
    `Work days: ${entries.extract(0, 6).reduce(|s, e, i| if i == 0 { e } else { s + ", " + e }, "")} | Days off: ${entries.extract(6).reduce(|s, e, i| if i == 0 { e } else { s + ", " + e }, "")}`
}

fn hvac_read(attributes) {
    zcl::read("hvacThermostat", attributes)
}

// writeEdgeHvac: the firmware rejects several writes unless a default response is requested
fn hvac_write(attribute, value, data_type) {
    zcl::write("hvacThermostat", attribute, data_type, value)
}

// readThenWriteEdgeHvac: some attributes need a read in the same session before a write
fn read_then_write(attribute, value, data_type) {
    [zcl::optional(hvac_read([attribute])), hvac_write(attribute, value, data_type)]
}

// writeThenReadEdgeHvac: read back after the display's MCU settled
fn write_then_read(attribute, value, data_type, read_attributes) {
    read_then_write(attribute, value, data_type) + [zcl::wait(1000), zcl::optional(hvac_read(read_attributes))]
}

// edgeReadAll: the device answers only about 14 attributes of a read, so small groups
fn read_all() {
    let read = |cluster, attributes| zcl::optional(zcl::read(cluster, attributes, #{ endpoint: 1 }));
    let custom = [0x8000, 0x8001, 0x8002, 0x8003, 0x8004, 0x8005, 0x8006, 0x8007, 0x800a, 0x800b, 0x8011, 0x8012,
        0x8013, 0x801d, 0x801f, 0x8020, 0x8021, 0x8022, 0x8023, 0x8024, 0x8025, 0x8029];
    let result = [
        read.call("genBasic", ["swBuildId", "dateCode"]),
        read.call("hvacThermostat", ["localTemp", "occupiedHeatingSetpoint", "occupiedCoolingSetpoint", "systemMode"]),
        read.call("hvacThermostat", ["runningState", "localTemperatureCalibration", "pIHeatingDemand", "programingOperMode"]),
        read.call("hvacThermostat", ["absMinHeatSetpointLimit", "absMaxHeatSetpointLimit"]),
    ];
    let i = 0;
    while i < custom.len() {
        result.push(read.call("hvacThermostat", custom.extract(i, 8)));
        i += 8;
    }
    result + [
        read.call("hvacUserInterfaceCfg", ["keypadLockout", "tempDisplayMode"]),
        read.call("seMetering", ["currentSummDelivered", "divisor", "multiplier"]),
        read.call("haElectricalMeasurement", ["activePower", "rmsCurrent", "acPowerMultiplier", "acPowerDivisor"]),
    ]
}

// fzEdge.edge_custom: the manufacturer attributes 0x8000.. by ID
fn edge_custom(msg, meta) {
    let result = #{};
    let fahrenheit = meta.state.temperature_display_mode == "fahrenheit";
    for key in msg.data.keys() {
        let value = msg.data[key];
        let id = js_number(key);
        if !is_integer(id) { continue; }
        switch id.to_int() {
            0x8000 => result.window_open_check = on_off_name(value),
            0x8001 => result.frost = on_off_name(value),
            0x8004 => result.sensor_mode = name_at(global::SENSOR_MODES, value),
            0x8005 => result.panel_brightness = value,
            0x8006 => {
                let faults = [];
                for bit in 0..8 {
                    if (value & (1 << bit)) != 0 { faults.push(global::FAULT_NAMES[bit]); }
                }
                result.fault = if faults.is_empty() { "none" } else { faults.reduce(|s, f, i| if i == 0 { f } else { s + "," + f }, "") };
            }
            0x800a => result.auto_time_sync_pending = on_off_name(value),
            0x800b => {
                // local wall-clock time stored as Unix seconds, so formatted without a time zone
                try {
                    let text = date_iso(value * 1000.0);
                    text.replace("T", " ");
                    result.clock_last_synced = text.sub_string(0, 19);
                } catch {
                    result.clock_last_synced = js_string(value);
                }
            }
            // Fahrenheit setpoint and temperature (°F x100), reported instead of the °C ones in Fahrenheit mode
            0x8011 => if fahrenheit { result.occupied_heating_setpoint = fahrenheit_to_celsius(value); },
            0x8012 => if fahrenheit { result.local_temperature = fahrenheit_to_celsius(value); },
            0x8013 => result.holiday_temp_set = value / 100.0,
            0x801f => result.vacation_mode = on_off_name(value),
            0x8020 => result.vacation_start = date_decode(value),
            0x8021 => result.vacation_end = date_decode(value),
            0x8022 => result.auto_time = on_off_name(value),
            // 5-minute steps
            0x8023 => result.countdown_set = value * 5,
            0x8025 => result.max_heat_temp = value / 10.0,
            0x8029 => result.screen_on_time = name_at(global::SCREEN_ON_TIMES, value),
            _ => (),
        }
    }
    let merged = meta.state + result;
    if msg.data.programingOperMode != () {
        merged.programming_operation_mode = programming_operation_mode(msg.data.programingOperMode);
    }
    result.thermostat_mode = thermostat_mode(merged.frost, merged.vacation_mode, merged.sensor_mode,
        merged.programming_operation_mode, merged.countdown_set ?? 0);
    result
}

// a `/set` that writes an ON / OFF attribute after reading it
fn on_off_set(key, attribute) {
    #{
        key: [key],
        convert_set: |key, value, meta| {
            let raw = get_from_lookup(value, global::ON_OFF, ());
            if raw == () { throw `Invalid ${key}: ${value}`; }
            let state = #{};
            state[key] = value;
            #{ actions: read_then_write(attribute, raw, "bool"), state: state }
        },
        convert_get: |key, meta| [hvac_read([attribute])],
    }
}

// a `/set` of a date written as days since 1970
fn date_set(key, attribute) {
    #{
        key: [key],
        convert_set: |key, value, meta| {
            let state = #{};
            state[key] = value;
            #{ actions: read_then_write(attribute, date_encode(value), "uint32"), state: state }
        },
        convert_get: |key, meta| [hvac_read([attribute])],
    }
}

let week_program_parameters = [];
for i in 0..32 { week_program_parameters.push(#{ name: `p${i}`, type: "uint8" }); }

device(#{
    zigbee_model: ["4566702", "4566703", "4512783", "4512784"],
    model: "4566702",
    vendor: "Namron",
    description: "Zigbee Edge Thermostat",
    ota: true,

    extend: [
        // only the commands: an attribute registration breaks the device's cluster-name dispatch
        custom_cluster("hvacThermostat", 513, #{}, #{ commands: #{
            setProgram: #{ id: 0x07, parameters: [#{ name: "runMode", type: "bool" }] },
            setEco: #{ id: 0x08, parameters: [#{ name: "ecoMode", type: "bool" }] },
        } }),
        custom_cluster("namronEdgeWeekProgram", 0xe002, #{}, #{ commands_response: #{
            weekProgram: #{ id: 0x07, parameters: week_program_parameters },
        } }),
        // edgeReadOnStartup
        extend(#{ on_event: [#{ events: ["start"], actions: read_all() }] }),
        numeric(#{ name: "regulator_percentage", cluster: "hvacThermostat", attribute: #{ id: 0x801d, type: "int16" },
            unit: "%", value_min: 0, value_max: 100, value_step: 1,
            description: "Output duty cycle when sensor_mode is \"regulator\".", reporting: false }),
        // read-only: writes to the Zigbee module's copy never reach the display
        numeric(#{ name: "regulator_cycle", cluster: "hvacThermostat", attribute: #{ id: 0x8007, type: "uint8" },
            unit: "min", access: "STATE_GET",
            description: "Regulator cycle length as held by the Zigbee module (read-only). The cycle is set on the device (1-30 min) and this value is not always updated from it, so it can differ from the display.",
            reporting: false }),
        enum_lookup(#{ name: "week_program", cluster: "hvacThermostat", attribute: #{ id: 0x8003, type: "enum8" },
            lookup: [["mon_fri_sat_sun", 0], ["mon_sat_sun", 1], ["no_time_off", 2], ["time_off", 3]], access: "STATE_GET",
            description: "Week program split set on the device (read-only): work days / days off. \"no_time_off\" = every day a work day, \"time_off\" = every day off. Changes made on the device show up at the next poll.",
            reporting: false }),
        enum_lookup(#{ name: "window_state", cluster: "hvacThermostat", attribute: #{ id: 0x8002, type: "bool" },
            lookup: [["closed", 0], ["open", 1]], access: "STATE", description: "Open-window detection result.", reporting: false }),
        // with no countdown running the firmware holds a meaningless value, shown as 0
        numeric(#{ name: "countdown_left", cluster: "hvacThermostat", attribute: #{ id: 0x8024, type: "uint32" },
            unit: "min", access: "STATE_GET", scale: |value, meta| if value > 120 { 0 } else { value },
            description: "Minutes left of a running countdown, as reported by the device.", reporting: false }),
        custom_local_temperature_calibration_range(#{ min: -10, max: 10 }),
        // the week program changed on the device is not reported, so it is read periodically
        extend(#{
            options: [e::numeric("week_program_poll_interval", access::SET).with_value_min(-1)
                .with_description("How often week_program is read from the device, in seconds (default: 900, -1 to disable).")],
            poll: #{ interval: 900, option: "week_program_poll_interval",
                actions: [zcl::read("hvacThermostat", [0x8003], #{ endpoint: 1 })] },
        }),
        on_off(#{ power_on_behavior: false }),
        humidity(),
        electricity_meter(#{ voltage: false, configure_reporting: false }),
    ],

    from_zigbee: [
        // fzEdge.basic
        #{ cluster: "genBasic", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
            let result = #{};
            if msg.data.swBuildId != () { result.firmware_version = msg.data.swBuildId; }
            if msg.data.dateCode != () { result.firmware_date = msg.data.dateCode; }
            result
        } },
        // fzEdge.thermostat: fz.thermostat without the bitmaps its lookups reject
        #{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
            let mode = msg.data.programingOperMode;
            let running = msg.data.runningState;
            msg.data.remove("programingOperMode");
            msg.data.remove("runningState");
            let result = if msg.data.len() > 0 { fz::thermostat().convert(msg, meta) ?? #{} } else { #{} };
            if mode != () { result.programming_operation_mode = programming_operation_mode(mode); }
            if running != () { result.running_state = running_state(running); }
            result
        } },
        #{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"], convert: |msg, meta| edge_custom(msg, meta) },
        fz::hvac_user_interface(),
        // fzEdge.week_program_schedule
        #{ cluster: "namronEdgeWeekProgram", types: ["commandWeekProgram"], convert: |msg, meta| {
            let bytes = [];
            for i in 0..32 { bytes.push(msg.data[`p${i}`] ?? 0); }
            #{ week_program_schedule: week_program_schedule(bytes, meta.state.temperature_display_mode == "fahrenheit") }
        } },
    ],

    // the device asks for the time by setting 0x800a: write the time to 0x800b, clear the flag, read both back
    responders: [#{
        cluster: "hvacThermostat",
        types: ["attributeReport", "readResponse"],
        respond: |msg, meta| {
            if msg.data["32778"] != 1 { return []; }
            let ep = #{ endpoint: msg.endpoint };
            [zcl::attempt([
                zcl::write("hvacThermostat", 0x800b, "uint32", local_time(), ep),
                zcl::write("hvacThermostat", 0x800a, "bool", 0, ep),
                zcl::read("hvacThermostat", [0x800a, 0x800b], ep),
            ])]
        },
    }],

    to_zigbee: [
        #{ key: ["system_mode"],
           convert_set: |key, value, meta| {
               if value == "cool" && meta.state.sensor_mode == "regulator" { throw "Cannot switch to cooling while in regulator mode"; }
               tz::thermostat_system_mode().convert_set(key, value, meta)
           },
           convert_get: |key, meta| tz::thermostat_system_mode().convert_get(key, meta) },
        tz::thermostat_occupied_heating_setpoint(),
        tz::thermostat_occupied_cooling_setpoint(),
        tz::thermostat_running_state(),
        #{ key: ["local_temperature"],
           convert_get: |key, meta| [hvac_read(if meta.state.temperature_display_mode == "fahrenheit" { [0x8012] } else { ["localTemp"] })] },
        tz::thermostat_local_temperature_calibration(),
        tz::thermostat_temperature_display_mode(),
        tz::thermostat_keypad_lockout(),
        // the device's own commands: writing programingOperMode 0 is ignored by the firmware
        #{ key: ["programming_operation_mode"],
           convert_set: |key, value, meta| {
               let opts = #{ disable_default_response: false };
               let clear_vacation_mode = zcl::attempt(read_then_write(0x801f, 0, "bool"));
               let actions = if value == "eco" {
                   [clear_vacation_mode, zcl::command("hvacThermostat", "setEco", #{ ecoMode: true }, opts)]
               } else {
                   [zcl::command("hvacThermostat", "setEco", #{ ecoMode: false }, opts), clear_vacation_mode,
                    zcl::command("hvacThermostat", "setProgram", #{ runMode: value == "schedule" }, opts)]
               };
               #{ actions: actions, state: #{ programming_operation_mode: value } }
           },
           convert_get: |key, meta| [hvac_read(["programingOperMode"])] },
        #{ key: ["sensor_mode"],
           convert_set: |key, value, meta| {
               let raw = global::SENSOR_MODES.index_of(value);
               if raw < 0 { throw `Invalid sensor_mode: ${value}`; }
               if value == "regulator" && meta.state.system_mode == "cool" { throw "Cannot switch to regulator mode while in cooling mode"; }
               // no optimistic state: the device keeps its mode when the mode's sensor is missing
               write_then_read(0x8004, raw, "enum8", [0x8004, 0x801d, 0x8007])
           },
           convert_get: |key, meta| [hvac_read([0x8004])] },
        #{ key: ["frost"],
           convert_set: |key, value, meta| #{ actions: read_then_write(0x8001, if value == "ON" { 1 } else { 0 }, "bool"), state: #{ frost: value } },
           convert_get: |key, meta| [hvac_read([0x8001])] },
        on_off_set("window_open_check", 0x8000),
        on_off_set("vacation_mode", 0x801f),
        date_set("vacation_start", 0x8020),
        date_set("vacation_end", 0x8021),
        on_off_set("auto_time", 0x8022),
        #{ key: ["sync_time"],
           convert_set: |key, value, meta| #{
               actions: read_then_write(0x800b, local_time(), "uint32") + read_then_write(0x800a, 0, "bool")
                   + [zcl::optional(hvac_read([0x800b]))],
               state: #{ sync_time: "sync" },
           },
           convert_get: |key, meta| [hvac_read([0x800a, 0x800b])] },
        #{ key: ["countdown_set"],
           convert_set: |key, value, meta| {
               let minutes = js_number(value);
               if minutes.is_nan || minutes < 0 || minutes > 120 || minutes % 5.0 != 0 {
                   throw "countdown_set must be a multiple of 5, between 0 and 120 (minutes)";
               }
               if meta.state.system_mode == "cool" { throw "Cannot set the countdown timer while in cooling mode"; }
               #{ actions: read_then_write(0x8023, (minutes / 5).to_int(), "enum8"), state: #{ countdown_set: minutes } }
           },
           convert_get: |key, meta| [hvac_read([0x8023])] },
        #{ key: ["screen_on_time"],
           convert_set: |key, value, meta| {
               let raw = global::SCREEN_ON_TIMES.index_of(value);
               if raw < 0 { throw `Invalid screen_on_time: ${value}`; }
               #{ actions: write_then_read(0x8029, raw, "enum8", [0x8029]), state: #{ screen_on_time: value } }
           },
           convert_get: |key, meta| [hvac_read([0x8029])] },
        #{ key: ["panel_brightness"],
           convert_set: |key, value, meta| {
               let num = math_round(value);
               if num.is_nan || num < 1 || num > 100 { throw "panel_brightness must be 1-100 (%)"; }
               #{ actions: write_then_read(0x8005, num.to_int(), "uint8", [0x8005]), state: #{ panel_brightness: num } }
           },
           convert_get: |key, meta| [hvac_read([0x8005])] },
        // the device keeps a separate °F value for its Fahrenheit mode; both are written
        #{ key: ["holiday_temp_set"],
           convert_set: |key, value, meta| {
               let num = js_number(value);
               if num.is_nan || num < 5 || num > 40 { throw "holiday_temp_set must be 5-40"; }
               #{ actions: [hvac_write(0x8013, math_round(num * 100).to_int(), "int16"),
                            hvac_write(0x801b, math_round(celsius_to_fahrenheit(num) * 100).to_int(), "int16")],
                  state: #{ holiday_temp_set: num } }
           },
           convert_get: |key, meta| [hvac_read([0x8013])] },
        #{ key: ["max_heat_temp"],
           convert_set: |key, value, meta| {
               let num = js_number(value);
               if num.is_nan || num < 15 || num > 35 { throw "max_heat_temp must be 15-35"; }
               #{ actions: [hvac_write(0x8025, math_round(num * 10).to_int(), "int16"),
                            hvac_write(0x8026, math_round(celsius_to_fahrenheit(num) * 10).to_int(), "int16")],
                  state: #{ max_heat_temp: num } }
           },
           convert_get: |key, meta| [hvac_read([0x8025])] },
    ],

    // binds one by one (genOta binding is not supported), every failure ignored
    configure: [
        zcl::optional(zcl::bind("genOnOff", #{ endpoint: 1 })),
        zcl::optional(zcl::bind("genTime", #{ endpoint: 1 })),
        zcl::optional(zcl::bind("hvacThermostat", #{ endpoint: 1 })),
        zcl::optional(zcl::bind("hvacUserInterfaceCfg", #{ endpoint: 1 })),
        zcl::optional(zcl::bind("msRelativeHumidity", #{ endpoint: 1 })),
        zcl::optional(zcl::bind("seMetering", #{ endpoint: 1 })),
        zcl::optional(zcl::bind("haElectricalMeasurement", #{ endpoint: 1 })),
        zcl::optional(zcl::report("hvacThermostat", "localTemp", 10, 300, 10, #{ endpoint: 1 })),
        zcl::optional(zcl::report("hvacThermostat", "occupiedHeatingSetpoint", 10, 300, 50, #{ endpoint: 1 })),
        zcl::optional(zcl::report("hvacThermostat", "occupiedCoolingSetpoint", 10, 300, 50, #{ endpoint: 1 })),
        zcl::optional(zcl::report("msRelativeHumidity", "measuredValue", 10, 300, 100, #{ endpoint: 1 })),
        zcl::optional(zcl::report("seMetering", "currentSummDelivered", 10, 300, 1, #{ endpoint: 1 })),
    ] + read_all() + [zcl::set_power_source("Mains (single phase)")],

    exposes: [
        e::climate().with_local_temperature().with_setpoint("occupied_heating_setpoint", 5, 35, 0.5)
            .with_system_mode(["off", "heat", "cool"]).with_running_state(["idle", "heat", "cool"])
            .with_local_temperature_calibration(-10, 10, 0.1).with_pi_heating_demand(),
        // kept out of the climate: Home Assistant would treat both setpoints as a range
        e::numeric("occupied_cooling_setpoint", access::ALL).with_unit("°C").with_value_min(10).with_value_max(40).with_value_step(0.5)
            .with_description("Cooling setpoint. The device has one setpoint on its display: writing this while heating also changes occupied_heating_setpoint. Cooling (system_mode cool) is only accepted with Equipment set to Water on the device; with Electric the device returns to heat."),
        e::enum_("programming_operation_mode", access::ALL, ["setpoint", "schedule", "eco"])
            .with_description("Run mode. \"setpoint\" = manual, \"schedule\" = follow the weekly program, \"eco\" = ECO mode."),
        e::enum_("thermostat_mode", access::STATE, ["manual", "schedule", "eco", "regulator", "frost", "holiday", "countdown"])
            .with_description("Convenience summary of which special mode is currently active (derived from the other attributes, read-only)."),
        e::enum_("sensor_mode", access::ALL, SENSOR_MODES)
            .with_description("Which sensor(s) control heating, or \"regulator\" for plain duty-cycle % control instead of a thermostat. A mode chosen on the device whose sensor is not connected is shown on the device but not reported, so this can then differ from the device."),
        e::text("week_program_schedule", access::STATE)
            .with_description("Week program times and temperatures (read-only), sent by the device when the program is changed on the device. Shows nothing until the program is changed."),
        e::binary("frost", access::ALL, "ON", "OFF").with_description("Frost protection. Only usable while system_mode is \"heat\"."),
        e::binary("window_open_check", access::ALL, "ON", "OFF").with_description("Open-window detection (auto pause heating)."),
        e::binary("keypad_lockout", access::ALL, "lock1", "unlock").with_description("Physical button lock on the device."),
        e::enum_("temperature_display_mode", access::ALL, ["celsius", "fahrenheit"]).with_description("Unit shown on the device's own screen."),
        e::numeric("panel_brightness", access::ALL).with_unit("%").with_value_min(1).with_value_max(100)
            .with_description("Display brightness while in use (\"Active backlight\" on the device)."),
        e::enum_("screen_on_time", access::ALL, SCREEN_ON_TIMES).with_description("How long the backlight stays on after a touch."),
        e::numeric("countdown_set", access::ALL).with_unit("min").with_value_min(0).with_value_max(120).with_value_step(5)
            .with_description("Countdown timer; heating stops when it reaches 0. 0 = cancelled. Not usable in cooling mode."),
        e::binary("vacation_mode", access::ALL, "ON", "OFF").with_description("Holds holiday_temp_set until vacation_end."),
        e::text("vacation_start", access::ALL).with_description("Vacation start date, format YYYY-MM-DD."),
        e::text("vacation_end", access::ALL).with_description("Vacation end date, format YYYY-MM-DD."),
        e::numeric("holiday_temp_set", access::ALL).with_unit("°C").with_value_min(5).with_value_max(40)
            .with_description("Target temperature while on vacation."),
        e::numeric("max_heat_temp", access::ALL).with_unit("°C").with_value_min(15).with_value_max(35)
            .with_description("Upper limit for the heating setpoint."),
        e::binary("auto_time", access::ALL, "ON", "OFF").with_description("Let the device auto-sync its clock from the coordinator."),
        e::enum_("sync_time", access::SET, ["sync"]).with_description("Write \"sync\" to push the current time to the device now."),
        e::text("clock_last_synced", access::STATE).with_description("Local time the device's clock was last set to."),
        e::text("fault", access::STATE)
            .with_description("Active faults reported by the device, or \"none\": zigbee_error (ERR1), bluetooth_error (ERR2), internal_sensor_error (ERR3), floor_sensor_error (ERR4), external_sensor_error (ERR5), overheat_error (ERR6), overload_error (ERR7)."),
        e::text("firmware_version", access::STATE).with_description("Reported software build ID."),
        e::text("firmware_date", access::STATE).with_description("Reported firmware date code."),
        // the device has the absolute limits but not min/maxHeatSetpointLimit
        e::numeric("abs_min_heat_setpoint_limit", access::STATE).with_unit("°C").with_description("Lowest heating setpoint the device allows."),
        e::numeric("abs_max_heat_setpoint_limit", access::STATE).with_unit("°C").with_description("Highest heating setpoint the device allows."),
    ],
});
