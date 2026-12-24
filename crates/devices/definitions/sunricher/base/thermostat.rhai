// The thermostat extends of herdsman-converters' lib/sunricher.ts (SR-ZG9093TRV), with
// `import "thermostat";`.
//
// herdsman keeps `awayOrBoostMode` in two store entries: thermostatPreset's converter under the
// device, the preset `/set` and thermostatCurrentHeatingSetpoint under endpoint 1 (herdsman's
// `getEntityKey` of an endpoint). Both are kept here, under the device with two keys.
const AWAY_OF_DEVICE = "awayOrBoostMode";
const AWAY_OF_ENDPOINT = "endpoint1_awayOrBoostMode";

// constants.thermostatSystemModes
const SYSTEM_MODES = [["0", "off"], ["1", "auto"], ["3", "cool"], ["4", "heat"], ["5", "emergency_heating"], ["6", "precooling"], ["7", "fan_only"], ["8", "dry"], ["9", "sleep"]];
// thermostatPreset's systemModeLookup
const PRESETS = [["0", "off"], ["1", "auto"], ["3", "cool"], ["4", "manual"], ["5", "emergency_heating"], ["6", "precooling"], ["7", "fan_only"], ["8", "dry"], ["9", "sleep"]];
const AWAY_OR_BOOST = [["0", "normal"], ["1", "away"], ["2", "forced"]];

// `lookup[key]` of herdsman's number keyed objects: `()` when missing
fn value_of(pairs, key) {
    for pair in pairs { if pair[0] == `${key}` { return pair[1]; } }
    ()
}

// utils.getKey(lookup, value, undefined, Number)
fn key_of(pairs, value) {
    for pair in pairs { if pair[1] == value { return parse_int(pair[0]); } }
    ()
}

fn system_mode_state(system_mode) {
    #{ preset: value_of(global::PRESETS, system_mode), system_mode: get_from_lookup(system_mode, global::SYSTEM_MODES) }
}

// sunricher.extend.thermostatPreset()
fn preset() {
    extend(#{
        from_zigbee: [#{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
            if !("systemMode" in msg.data) && !("awayOrBoostMode" in msg.data) { return (); }
            let system_mode = msg.data.systemMode ?? store_get(meta, "systemMode");
            let away = msg.data.awayOrBoostMode ?? store_get(meta, global::AWAY_OF_DEVICE);
            store_put(meta, "systemMode", system_mode);
            store_put(meta, global::AWAY_OF_DEVICE, away);
            let result = #{};
            if away != () && away != 0 {
                result.preset = get_from_lookup(away, global::AWAY_OR_BOOST);
                result.away_or_boost_mode = get_from_lookup(away, global::AWAY_OR_BOOST);
                if system_mode != () { result.system_mode = get_from_lookup(system_mode, global::SYSTEM_MODES); }
            } else if system_mode != () {
                result.preset = get_from_lookup(system_mode, global::PRESETS);
                result.system_mode = get_from_lookup(system_mode, global::SYSTEM_MODES);
                if away != () { result.away_or_boost_mode = get_from_lookup(away, global::AWAY_OR_BOOST); }
            }
            result
        } }],
        to_zigbee: [
            #{ key: ["preset"], convert_set: |key, value, meta| {
                if value == "away" || value == "forced" {
                    let away = if value == "away" { 1 } else { 2 };
                    store_put(meta, global::AWAY_OF_ENDPOINT, away);
                    let actions = [];
                    if value == "away" { actions.push(zcl::read("hvacThermostat", ["unoccupiedHeatingSetpoint"])); }
                    actions.push(zcl::write("hvacThermostat", [["awayOrBoostMode", away]]));
                    return #{ actions: actions, state: #{ preset: value, away_or_boost_mode: value } };
                }
                store_put(meta, global::AWAY_OF_ENDPOINT, 0);
                let system_mode = key_of(global::PRESETS, value);
                if system_mode == () {
                    // herdsman writes `undefined`, which Node's Buffer writes as 0
                    return #{ actions: [zcl::write("hvacThermostat", [["systemMode", 0]])] };
                }
                #{ actions: [zcl::write("hvacThermostat", [["systemMode", system_mode]])], state: system_mode_state(system_mode) }
            } },
            #{ key: ["system_mode"],
               convert_set: |key, value, meta| {
                   let system_mode = key_of(global::SYSTEM_MODES, value);
                   if system_mode == () { throw `Invalid system mode: ${value}`; }
                   #{ actions: [zcl::write("hvacThermostat", [["systemMode", system_mode]])], state: system_mode_state(system_mode) }
               },
               convert_get: |key, meta| [zcl::read("hvacThermostat", ["systemMode"])] },
        ],
        configure: [
            zcl::read("hvacThermostat", ["systemMode"], #{ endpoint: 1 }),
            zcl::read("hvacThermostat", ["awayOrBoostMode"], #{ endpoint: 1 }),
            zcl::bind("hvacThermostat", #{ endpoint: 1 }),
            zcl::report("hvacThermostat", "systemMode", 10, 3600, (), #{ endpoint: 1 }),
            zcl::report("hvacThermostat", "awayOrBoostMode", 10, 3600, (), #{ endpoint: 1 }),
        ],
    })
}

// The current heating setpoint of a report: the unoccupied one in away mode
fn heating_setpoint(data, away) {
    let process = |v| if v == () { () } else { precision_round(v, 2) / 100.0 };
    let occupied = process.call(data.occupiedHeatingSetpoint);
    let unoccupied = process.call(data.unoccupiedHeatingSetpoint);
    if away == 1 && unoccupied != () { return #{ current_heating_setpoint: unoccupied }; }
    if occupied != () { return #{ current_heating_setpoint: occupied }; }
    #{}
}

fn has_heating_setpoints(data) {
    "occupiedHeatingSetpoint" in data || "unoccupiedHeatingSetpoint" in data
}

// utils.normalizeCelsiusVersionOfFahrenheit
fn normalize_celsius_version_of_fahrenheit(value) {
    let fahrenheit = value * 1.8 + 32;
    let rounded = js_number(to_fixed(math_round(js_number(to_fixed(fahrenheit * 2, 1))) / 2.0, 1));
    js_number(to_fixed((rounded - 32) / 1.8, 2))
}

// sunricher.extend.thermostatCurrentHeatingSetpoint()
fn current_heating_setpoint() {
    extend(#{
        // herdsman's converter awaits the read of the mode when it isn't stored: the converter
        // publishes only with a known mode, the responder reads it and publishes otherwise
        from_zigbee: [#{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
            if !has_heating_setpoints(msg.data) { return (); }
            let away = msg.data.awayOrBoostMode ?? store_get(meta, global::AWAY_OF_ENDPOINT);
            if away == () { return (); }
            heating_setpoint(msg.data, away)
        } }],
        responders: [#{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"], respond: |msg, meta| {
            if !has_heating_setpoints(msg.data) || msg.data.awayOrBoostMode != () { return []; }
            if store_get(meta, global::AWAY_OF_ENDPOINT) != () { return []; }
            // getAwayOrBoostMode(msg.device.getEndpoint(1))
            let data = msg.data;
            [zcl::read_then(zcl::read("hvacThermostat", ["awayOrBoostMode"], #{ endpoint: 1 }), |values, meta| {
                store_put(meta, global::AWAY_OF_ENDPOINT, values.awayOrBoostMode);
                [zcl::publish_state(heating_setpoint(data, values.awayOrBoostMode))]
            })]
        } }],
        to_zigbee: [#{ key: ["current_heating_setpoint"],
            convert_set: |key, value, meta| {
                assert_number(value, key);
                let converted = if meta.options.thermostat_unit == "fahrenheit" {
                    math_round(normalize_celsius_version_of_fahrenheit(value) * 100)
                } else {
                    js_number(to_fixed(math_round(js_number(to_fixed(value * 2, 1))) / 2.0, 1)) * 100
                };
                let write = |away| {
                    let attribute = if away == 1 { "unoccupiedHeatingSetpoint" } else { "occupiedHeatingSetpoint" };
                    #{ actions: [zcl::write("hvacThermostat", [[attribute, converted]])], state: #{ current_heating_setpoint: value } }
                };
                let away = store_get(meta, global::AWAY_OF_ENDPOINT);
                if away != () { return write.call(away); }
                zcl::read_then(zcl::read("hvacThermostat", ["awayOrBoostMode"]), |values, meta| {
                    store_put(meta, global::AWAY_OF_ENDPOINT, values.awayOrBoostMode);
                    write.call(values.awayOrBoostMode)
                })
            },
            convert_get: |key, meta| [zcl::read("hvacThermostat", ["occupiedHeatingSetpoint", "unoccupiedHeatingSetpoint"])] }],
        configure: [
            zcl::read("hvacThermostat", ["occupiedHeatingSetpoint", "unoccupiedHeatingSetpoint"], #{ endpoint: 1 }),
            zcl::bind("hvacThermostat", #{ endpoint: 1 }),
            zcl::report("hvacThermostat", "occupiedHeatingSetpoint", 0, 3600, 10, #{ endpoint: 1 }),
            zcl::report("hvacThermostat", "unoccupiedHeatingSetpoint", 0, 3600, 10, #{ endpoint: 1 }),
        ],
    })
}

// constants.thermostatDayOfWeek
const DAYS = ["sunday", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "away_or_vacation"];

fn pad(n) { if n < 10 { `0${n}` } else { `${n}` } }

fn digit_pair(text, max) {
    if text.len() != 2 { return (); }
    for c in text { if c < '0' || c > '9' { return (); } }
    let n = parse_int(text);
    if n > max { () } else { n }
}

// /^(0[0-9]|1[0-9]|2[0-3]):([0-5][0-9])\/(\d+(\.\d+)?)$/: `()` when the text doesn't match
fn parse_transition(text) {
    let halves = text.split("/");
    if halves.len() != 2 { return (); }
    let time = halves[0].split(":");
    if time.len() != 2 { return (); }
    let hours = digit_pair(time[0], 23);
    let minutes = digit_pair(time[1], 59);
    if hours == () || minutes == () { return (); }
    let parts = halves[1].split(".");
    if parts.len() > 2 { return (); }
    for part in parts {
        if part.len() == 0 { return (); }
        for c in part { if c < '0' || c > '9' { return (); } }
    }
    #{ hours: hours, minutes: minutes, temperature: js_number(halves[1]) }
}

// sunricher.extend.thermostatWeeklySchedule()
fn weekly_schedule() {
    let days = ["sunday", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday"];
    extend(#{
        exposes: days.map(|day| e::text(`schedule_${day}`, access::ALL).with_description(`Schedule for ${day.sub_string(0, 1).to_upper()}${day.sub_string(1)}, example: "06:00/21.0 12:00/21.0 18:00/21.0 22:00/16.0"`).with_category("config")),
        from_zigbee: [#{ cluster: "hvacThermostat", types: ["commandGetWeeklyScheduleRsp"], convert: |msg, meta| {
            let day = ();
            for (name, i) in global::DAYS {
                if (msg.data.dayofweek & (1 << i)) != 0 { day = name; break; }
            }
            // herdsman's `.find(..)[1]` of no day
            if day == () { throw "Cannot read properties of undefined (reading '1')"; }
            let transitions = msg.data.transitions.map(|t| `${pad(t.transitionTime / 60)}:${pad(t.transitionTime % 60)}/${js_string(t.heatSetpoint / 100.0)}`);
            transitions.sort();
            let result = meta.state.weekly_schedule ?? #{};
            result[`schedule_${day}`] = join(transitions, " ");
            result
        } }],
        to_zigbee: [#{ key: days.map(|day| `schedule_${day}`),
            convert_set: |key, value, meta| {
                let day_name = key.sub_string("schedule_".len());
                assert_string(value, day_name);
                let day_key = global::DAYS.index_of(day_name.to_lower());
                if day_key < 0 { throw `Invalid schedule: invalid day name, found: ${day_name}`; }
                let transitions = value.split(" ");
                transitions.sort();
                if transitions.len() != 4 { throw "Invalid schedule: days must have exactly 4 transitions"; }
                let payload = #{ dayofweek: 1 << day_key, numoftrans: transitions.len(), mode: 1, transitions: transitions.map(|text| {
                    let t = parse_transition(text);
                    if t == () { throw `Invalid schedule: transitions must be in format HH:mm/temperature (e.g. 12:00/15.5), found: ${text}`; }
                    if t.temperature < 4 || t.temperature > 35 {
                        throw `Invalid schedule: temperature value must be between 4-35 (inclusive), found: ${js_string(t.temperature)}`;
                    }
                    #{ transitionTime: t.hours * 60 + t.minutes, heatSetpoint: math_round(t.temperature * 100) }
                }) };
                [zcl::command("hvacThermostat", "setWeeklySchedule", payload)]
            },
            convert_get: |key, meta| {
                let day_key = global::DAYS.index_of(key.sub_string("schedule_".len()).to_lower());
                [zcl::command("hvacThermostat", "getWeeklySchedule", #{ daystoreturn: if day_key < 0 { 0xff } else { 1 << day_key }, modetoreturn: 1 })]
            } }],
        configure: [zcl::command("hvacThermostat", "getWeeklySchedule", #{ daystoreturn: 0xff, modetoreturn: 1 }, #{ endpoint: 1 })],
    })
}

// sunricher.extend.thermostatChildLock()
fn child_lock() {
    extend(#{
        exposes: [e::binary("child_lock", access::ALL, "LOCK", "UNLOCK").with_description("Enables/disables physical input on the device")],
        from_zigbee: [#{ cluster: "hvacUserInterfaceCfg", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
            if "keypadLockout" in msg.data {
                return #{ child_lock: if msg.data.keypadLockout == 0 { "UNLOCK" } else { "LOCK" } };
            }
            #{}
        } }],
        to_zigbee: [#{ key: ["child_lock"],
            convert_set: |key, value, meta| #{
                actions: [zcl::write("hvacUserInterfaceCfg", [["keypadLockout", if value == "LOCK" { 1 } else { 0 }]])],
                state: #{ child_lock: value } },
            convert_get: |key, meta| [zcl::read("hvacUserInterfaceCfg", ["keypadLockout"])] }],
        configure: [
            zcl::bind("hvacUserInterfaceCfg", #{ endpoint: 1 }),
            zcl::read("hvacUserInterfaceCfg", ["keypadLockout"], #{ endpoint: 1 }),
            zcl::report("hvacUserInterfaceCfg", "keypadLockout", 10, 3600, (), #{ endpoint: 1 }),
        ],
    })
}
