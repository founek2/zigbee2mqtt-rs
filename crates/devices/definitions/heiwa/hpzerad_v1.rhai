// Heiwa HPZERAD-V1 — Ernest thermostat (OEM Eurevia)
// Port of the zigbee-herdsman-converters definition (src/devices/heiwa.ts, "HPZERAD-V1").
// The setpoint, the profile and the zone icon are confirmed by reading them back after the write.

const THERMOSTAT = "hvacThermostat";
const PROFILES = [["off", 0], ["eco", 1], ["reduced", 2], ["comfort", 3]];
// every attribute of heiwaAttributes but the profile request, in its order
const REFRESH = [0x040f, 0x0414, 0x0415, 0x0420, 0x0421, 0x0422, 0x0423, 0x0424, 0x0425, 0x0426, 0x0428, 0x0441, 0x0442,
                 0x0461, 0x0462, 0x0466, 0x0467, 0x0468, 0x046a, 0x0471, 0x0474, 0x0475, 0x0476];
const TYPES = #{ "32": "uint8", "33": "uint16", "41": "int16" };

fn profile_name(raw) {
    for p in global::PROFILES { if p[1] == raw { return p[0]; } }
    ()
}

// withNumericValidation(m.numeric(args), validateRange(min, max, step)): m.numeric's write after
// the checks
fn checked(args, min, max, step) {
    let type_name = global::TYPES[`${args.attribute.type}`];
    let scale = args.scale ?? 1;
    numeric(args + #{ tz_convert_set: |key, value, meta| {
        assert_number(value, key);
        if !js_number(value).is_finite() || value < min || value > max {
            throw `${key} must be between ${js_string(min)} and ${js_string(max)}`;
        }
        let steps = (value - min) / step;
        if (steps - math_round(steps)).abs() > 1e-9 { throw `${key} must use ${js_string(step)} increments`; }
        let state = #{};
        state[key] = value;
        #{ actions: [zcl::write(global::THERMOSTAT, args.attribute.id, type_name, math_round(value * scale))], state: state }
    } })
}

// heiwaThermostat: the climate expose, the displayed temperature and setpoint, and the system mode
fn thermostat_extend() {
    [
        extend(#{ exposes: [e::climate().with_setpoint("current_heating_setpoint", 18, 27, 0.5).with_local_temperature()] }),
        without_exposes(numeric(#{ name: "local_temperature", cluster: "hvacThermostat", attribute: #{ id: 0x0420, type: 41 }, description: "Temperature used by the stock display", unit: "°C", access: "STATE", scale: 10, reporting: #{ min: "MIN", max: "1_HOUR", change: 1 } })),
        without_exposes(without_to_zigbee(numeric(#{ name: "current_heating_setpoint", cluster: "hvacThermostat", attribute: #{ id: 0x046a, type: 33 }, description: "Setpoint currently displayed by the thermostat", unit: "°C", access: "STATE_GET", scale: 10, reporting: #{ min: 1, max: "MAX", change: 5 } }))),
        extend(#{
            from_zigbee: [#{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
                let standard = fz::thermostat().convert(msg, meta);
                if standard != () && standard.system_mode != () {
                    #{ system_mode: standard.system_mode, remote_power: if standard.system_mode == "off" { "OFF" } else { "ON" } }
                }
            } }],
            to_zigbee: [#{ key: ["current_heating_setpoint"],
                convert_set: |key, value, meta| {
                    assert_number(value, key);
                    if !js_number(value).is_finite() || value < 18 || value > 27 || math_round(value * 2) != value * 2 {
                        throw `${key} must be between 18 and 27 °C in 0.5 °C increments, got ${js_string(value)}`;
                    }
                    [
                        zcl::write("hvacThermostat", [["occupiedCoolingSetpoint", (value - 1.5) * 100], ["occupiedHeatingSetpoint", (value + 1.5) * 100]]),
                        zcl::read_then(zcl::read("hvacThermostat", [0x046a]), |values, meta| {
                            let confirmed = values["1130"];
                            if confirmed != value * 10 { throw `Setpoint ${js_string(value)} °C was not confirmed by the thermostat`; }
                            #{ state: #{ current_heating_setpoint: confirmed / 10.0 } }
                        }),
                    ]
                },
                convert_get: |key, meta| [zcl::read("hvacThermostat", [0x046a])] }],
        }),
    ]
}

// profileControl: the request, then up to four reads of the active profile 500 ms apart
fn confirm_profile(name, requested, attempt) {
    [
        zcl::wait(500),
        zcl::read_then(zcl::read("hvacThermostat", [0x0474]), |values, meta| {
            if values["1140"] == requested {
                return #{ state: #{ profile: name, active_profile: name, remote_power: if requested == 0 { "OFF" } else { "ON" } } };
            }
            if attempt >= 3 { throw `Profile request ${name} was not confirmed by the thermostat`; }
            #{ actions: confirm_profile(name, requested, attempt + 1) }
        }),
    ]
}

// zoneDemandIcon's write order: the icon that goes off first
fn zone_icon_set(key, value, meta) {
    assert_string(value, key);
    let target = switch value { "none" => [0, 0], "heating" => [1, 0], "cooling" => [0, 1], _ => () };
    if target == () { throw `Unsupported ${key} value: ${value}`; }
    let heating = zcl::write("hvacThermostat", 0x0475, "enum8", target[0]);
    let cooling = zcl::write("hvacThermostat", 0x0476, "enum8", target[1]);
    let writes = if value == "heating" { [cooling, heating] } else { [heating, cooling] };
    writes + [zcl::read_then(zcl::read("hvacThermostat", [0x0475, 0x0476]), |values, meta| {
        if values["1141"] != target[0] || values["1142"] != target[1] {
            throw `Zone demand icon ${value} was not confirmed by the thermostat`;
        }
        #{ state: #{ zone_demand_icon: value } }
    })]
}

device(#{
    fingerprint: [
        #{ model_id: "Thermostat_RF_Model_00000000000", manufacturer_name: "Eurevia" },
    ],
    model: "HPZERAD-V1",
    vendor: "Heiwa",
    description: "Ernest thermostat (OEM Eurevia)",

    extend: [
        device_endpoints(#{ endpoints: [["default", 25]] }),
        thermostat_extend(),
        numeric(#{ name: "display_temperature", cluster: "hvacThermostat", attribute: #{ id: 1056, type: 41 }, description: "Temperature used by the stock display", unit: "°C", access: "STATE", scale: 10, reporting: false }),
        checked(#{ name: "temperature_offset", cluster: "hvacThermostat", attribute: #{ id: 1057, type: 41 }, description: "Temperature sensor offset", unit: "°C", value_min: -5, value_max: 5, value_step: 0.1, scale: 10, entity_category: "config", reporting: false }, -5, 5, 0.1),
        numeric(#{ name: "humidity", cluster: "hvacThermostat", attribute: #{ id: 1058, type: 32 }, description: "Measured relative humidity", unit: "%", access: "STATE", reporting: #{ min: "10_SECONDS", max: "1_HOUR", change: 1 } }),
        checked(#{ name: "humidity_offset", cluster: "hvacThermostat", attribute: #{ id: 1059, type: 41 }, description: "Humidity sensor offset", unit: "%", value_min: -20, value_max: 20, value_step: 1, entity_category: "config", reporting: false }, -20, 20, 1),
        numeric(#{ name: "co2", cluster: "hvacThermostat", attribute: #{ id: 1060, type: 33 }, description: "Remains zero on variants without a CO2 sensor", unit: "ppm", access: "STATE", reporting: false }),
        checked(#{ name: "co2_offset", cluster: "hvacThermostat", attribute: #{ id: 1061, type: 41 }, description: "CO2 sensor offset", unit: "ppm", value_min: -1000, value_max: 1000, value_step: 1, entity_category: "config", reporting: false }, -1000, 1000, 1),
        checked(#{ name: "display_brightness", cluster: "hvacThermostat", attribute: #{ id: 1062, type: 32 }, description: "Stock display brightness", value_min: 0, value_max: 10, value_step: 1, scale: 5, entity_category: "config", reporting: false }, 0, 10, 1),
        enum_lookup(#{ name: "language", cluster: "hvacThermostat", attribute: #{ id: 1044, type: 48 }, description: "Language used by the stock display", lookup: [["french", 0], ["english", 1]], entity_category: "config", reporting: false }),
        enum_lookup(#{ name: "temperature_unit", cluster: "hvacThermostat", attribute: #{ id: 1045, type: 48 }, description: "Temperature unit used by the stock display", lookup: [["celsius", 0], ["fahrenheit", 1]], entity_category: "config", reporting: false }),
        enum_lookup(#{ name: "humidity_display", cluster: "hvacThermostat", attribute: #{ id: 1089, type: 48 }, description: "Whether humidity is shown on the stock display", lookup: [["hidden", 0], ["shown", 1]], entity_category: "config", reporting: false }),
        enum_lookup(#{ name: "co2_display", cluster: "hvacThermostat", attribute: #{ id: 1090, type: 48 }, description: "Whether CO2 is shown on the stock display", lookup: [["hidden", 0], ["shown", 1]], entity_category: "config", reporting: false }),
        enum_lookup(#{ name: "display_temperature_source", cluster: "hvacThermostat", attribute: #{ id: 1121, type: 48 }, description: "Temperature source used by the stock display", lookup: [["temperature_1", 1], ["temperature_2", 2]], entity_category: "config", reporting: false }),
        binary(#{ name: "setpoint_only_ui", cluster: "hvacThermostat", attribute: #{ id: 1137, type: 48 }, description: "Hide the local M/profile menu while keeping the setpoint arrows", value_on: ["ON", 1], value_off: ["OFF", 0], entity_category: "config", reporting: false }),
        checked(#{ name: "setpoint_central", cluster: "hvacThermostat", attribute: #{ id: 1122, type: 33 }, description: "Central setpoint", unit: "°C", value_min: 18, value_max: 27, value_step: 0.5, scale: 10, entity_category: "config", reporting: false }, 18, 27, 0.5),
        checked(#{ name: "setpoint_minimum", cluster: "hvacThermostat", attribute: #{ id: 1128, type: 33 }, description: "Minimum local setpoint", unit: "°C", value_min: 18, value_max: 27, value_step: 0.5, scale: 10, entity_category: "config", reporting: false }, 18, 27, 0.5),
        checked(#{ name: "setpoint_maximum", cluster: "hvacThermostat", attribute: #{ id: 1127, type: 33 }, description: "Maximum local setpoint", unit: "°C", value_min: 18, value_max: 27, value_step: 0.5, scale: 10, entity_category: "config", reporting: false }, 18, 27, 0.5),
        numeric(#{ name: "setpoint_step", cluster: "hvacThermostat", attribute: #{ id: 0x0466, type: 48 }, description: "Local setpoint increment", unit: "°C", value_min: 0.5, value_max: 1, value_step: 0.5, entity_category: "config", reporting: false,
                   scale: #{ from: |v, meta| if v == 0 { 1 } else { 0.5 },
                             to: |v, meta| if v == 1 { 0 } else if v == 0.5 { 1 } else { throw "setpoint_step must be 0.5 or 1.0"; } } }),
        text(#{ name: "room_name", cluster: "hvacThermostat", attribute: #{ id: 0x0428, type: 66 }, description: "Room name shown by the stock UI; maximum 16 characters", entity_category: "config",
                validate: |value, meta| {
                    assert_string(value, "room_name");
                    if value.len() > 16 { throw "room_name must contain at most 16 characters"; }
                } }),
        // profileControl: m.enumLookup without its converter, the request confirmed by the active profile
        without_from_zigbee(enum_lookup(#{ name: "profile", cluster: "hvacThermostat", attribute: #{ id: 0x0473, type: 48 }, description: "Request a stock thermostat profile", lookup: global::PROFILES, reporting: false,
            tz_convert_set: |key, value, meta| {
                assert_string(value, key);
                let requested = ();
                for p in global::PROFILES { if p[0] == value { requested = p[1]; } }
                if requested == () { throw `Unsupported profile: ${value}`; }
                #{ actions: [zcl::write("hvacThermostat", 0x0473, "enum8", requested)] + confirm_profile(value, requested, 0) }
            },
            tz_convert_get: |key, meta| [zcl::read("hvacThermostat", [0x0474])] })),
        without_from_zigbee(enum_lookup(#{ name: "active_profile", cluster: "hvacThermostat", attribute: #{ id: 0x0474, type: 48 }, description: "Stock thermostat profile currently active", lookup: global::PROFILES, access: "STATE", reporting: #{ min: 1, max: "MAX", change: () } })),
        extend(#{ from_zigbee: [#{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
            let raw = msg.data["1140"];
            if raw == () { return; }
            assert_number(raw);
            let profile = profile_name(raw);
            if profile != () { #{ profile: profile, active_profile: profile, remote_power: if profile == "off" { "OFF" } else { "ON" } } }
        } }] }),
        extend(#{ exposes: [e::binary("remote_power", access::STATE, "ON", "OFF")] }),
        extend(#{
            exposes: [e::enum_("zone_demand_icon", access::ALL, ["none", "heating", "cooling"])],
            from_zigbee: [#{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
                let heating = msg.data["1141"];
                let cooling = msg.data["1142"];
                if heating == () && cooling == () { return; }
                #{ zone_demand_icon: if heating != 0 && heating != () { "heating" } else if cooling != 0 && cooling != () { "cooling" } else { "none" } }
            } }],
            to_zigbee: [#{ key: ["zone_demand_icon"], convert_set: |key, value, meta| zone_icon_set(key, value, meta),
                           convert_get: |key, meta| [zcl::read("hvacThermostat", [0x0475, 0x0476])] }],
        }),
        // batteryPercentage: from the voltage
        without_from_zigbee(numeric(#{ name: "battery", cluster: "hvacThermostat", attribute: #{ id: 0x040f, type: 33 }, description: "Estimated remaining battery percentage", unit: "%", access: "STATE", value_min: 0, value_max: 100, value_step: 25, reporting: false })),
        extend(#{ from_zigbee: [#{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
            let raw = msg.data["1039"];
            if raw == () { return; }
            assert_number(raw);
            let voltage = raw / 100.0;
            #{ battery: if voltage >= 6.0 { 100 } else if voltage >= 5.9 { 75 } else if voltage >= 5.8 { 50 } else if voltage >= 5.7 { 25 } else { 0 } }
        } }] }),
        numeric(#{ name: "battery_voltage", cluster: "hvacThermostat", attribute: #{ id: 1039, type: 33 }, description: "Reported battery voltage", unit: "V", access: "STATE_GET", scale: 100, entity_category: "diagnostic", reporting: false }),
        // refreshControl
        extend(#{
            exposes: [e::enum_("refresh", access::SET, ["press"])],
            to_zigbee: [#{ key: ["refresh"], convert_set: |key, value, meta| {
                if value != "press" { throw `${key} only supports press`; }
                #{ actions: [zcl::read("hvacThermostat", global::REFRESH)], state: #{ refresh: "press" } }
            } }],
        }),
        // initialRead
        extend(#{ configure: [zcl::read("hvacThermostat", global::REFRESH, #{ endpoint: 25 })] }),
    ],
});
