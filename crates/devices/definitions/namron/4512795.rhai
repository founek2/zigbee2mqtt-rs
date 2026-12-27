// Namron 4512795 — Simplify thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4512795").

device(#{
    zigbee_model: ["4512795", "4512796"],
    model: "4512795",
    vendor: "Namron",
    description: "Simplify thermostat",
    white_label: [
        #{ vendor: "Namron", model: "4512796", description: "Simplify thermostat (black)", fingerprint: [#{ model_id: "4512796" }] },
    ],
    ota: true,

    extend: [
        extend(#{
            // fzSimplifyThermostat
            from_zigbee: [#{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"],
                convert: |msg, meta| {
                    let data = msg.data;
                    let result = #{};
                    if data.localTemp != () { result.local_temperature = precision_round(data.localTemp / 100.0, 2); }
                    if data.localTemperatureCalibration != () { result.local_temperature_calibration = data.localTemperatureCalibration / 10.0; }
                    if data.occupiedHeatingSetpoint != () { result.occupied_heating_setpoint = data.occupiedHeatingSetpoint / 100.0; }
                    if data.runningState != () { result.running_state = if data.runningState == 0 { "heat" } else { "idle" }; }
                    result
                } }],
            // the device asks for the time by setting 0x800a: write it to 0x800b and clear the flag
            responders: [#{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"],
                respond: |msg, meta| {
                    if msg.data["32778"] != 1 { return []; }
                    let options = #{ endpoint: msg.endpoint };
                    [zcl::attempt([
                        zcl::write_local_time("hvacThermostat", 0x800b, "uint32", #{ endpoint: msg.endpoint, epoch: 1970 }),
                        zcl::write("hvacThermostat", 0x800a, "bool", 0, options),
                    ])]
                } }],
        }),
        thermostat(#{ local_temperature: #{ from_zigbee: #{ skip: true }, configure: #{ reporting: #{ "min": 30, "max": "1_HOUR", "change": 10 } } }, local_temperature_calibration: #{ values: #{ "min": -10, "max": 10, "step": 0.5 } }, setpoints: #{ values: #{ "occupiedHeatingSetpoint": #{ "min": 5, "max": 40, "step": 0.5 } } }, running_state: #{ values: ["idle", "heat"], configure: #{ reporting: false } }, system_mode: #{ values: ["off", "heat"], to_zigbee: #{ skip: true }, configure: #{ skip: true } } }),
        on_off(#{ power_on_behavior: false }),
        // simplifyThermostatSystemMode: on / off is the system mode
        extend(#{
            from_zigbee: [#{ cluster: "genOnOff", types: ["attributeReport", "readResponse"],
                convert: |msg, meta| {
                    if msg.data.onOff == () { return (); }
                    #{ system_mode: if js_truthy(msg.data.onOff) { "heat" } else { "off" } }
                } }],
            to_zigbee: [#{ key: ["system_mode"],
                convert_set: |key, value, meta| #{
                    actions: [zcl::command("genOnOff", get_from_lookup(value, [["off", "off"], ["heat", "on"]]), #{})],
                    state: #{ system_mode: value } },
                convert_get: |key, meta| [zcl::read("genOnOff", ["onOff"])] }],
        }),
        identify(),
        humidity(#{ reporting: false }),
        electricity_meter(#{ configure_reporting: false }),
        extend(#{ configure: [
            reporting::read_electrical_measurement_multiplier_divisors(#{ endpoint: 1 }),
            reporting::read_metering_multiplier_divisor(#{ endpoint: 1 }),
        ] }),
        enum_lookup(#{ name: "preset", cluster: "hvacThermostat", attribute: "systemMode", lookup: [["manual", 0], ["home", 1], ["away", 2], ["sleep", 3], ["holiday", 4]], description: "Preset", reporting: #{ min: "MIN", max: "1_HOUR", change: 0 } }),
        enum_lookup(#{ name: "fault", cluster: "hvacThermostat", attribute: #{ id: 32774, type: 24 }, lookup: [["none", 0], ["zigbee_error", 2], ["bluetooth_error", 4], ["internal_sensor_error", 8], ["floor_sensor_error", 16], ["external_sensor_error", 32], ["overheat", 64], ["overload", 128]], description: "Error shown on the display (ERR1-ERR7)", access: "STATE_GET", entity_category: "diagnostic" }),
        binary(#{ name: "child_lock", cluster: "hvacUserInterfaceCfg", attribute: "keypadLockout", value_on: ["LOCK", 1], value_off: ["UNLOCK", 0], description: "Locks all buttons on the thermostat" }),
        binary(#{ name: "system_lock", cluster: "hvacThermostat", attribute: #{ id: 32830, type: 48 }, value_on: ["ON", 1], value_off: ["OFF", 0], description: "Locks access to the settings menu, the setpoint can still be changed", access: "ALL", entity_category: "config" }),
        binary(#{ name: "window_open_check", cluster: "hvacThermostat", attribute: #{ id: 32768, type: 16 }, value_on: ["ON", 1], value_off: ["OFF", 0], description: "Enable open window detection", access: "ALL", entity_category: "config" }),
        binary(#{ name: "window_open", cluster: "hvacThermostat", attribute: #{ id: 32770, type: 16 }, value_on: ["ON", 1], value_off: ["OFF", 0], description: "Open window detected", access: "STATE_GET", entity_category: "diagnostic" }),
        binary(#{ name: "frost_protection", cluster: "hvacThermostat", attribute: #{ id: 32769, type: 16 }, value_on: ["ON", 1], value_off: ["OFF", 0], description: "Enable frost protection", access: "ALL", entity_category: "config" }),
        binary(#{ name: "auto_time", cluster: "hvacThermostat", attribute: #{ id: 32802, type: 16 }, value_on: ["ON", 1], value_off: ["OFF", 0], description: "Automatically set time", access: "ALL", entity_category: "config" }),
        binary(#{ name: "adaptive_function", cluster: "hvacThermostat", attribute: #{ id: 32821, type: 16 }, value_on: ["ON", 1], value_off: ["OFF", 0], description: "Adaptive heating", access: "ALL", entity_category: "config" }),
        binary(#{ name: "idle_screen", cluster: "hvacThermostat", attribute: #{ id: 32829, type: 16 }, value_on: ["ON", 1], value_off: ["OFF", 0], description: "Show idle screen", access: "ALL", entity_category: "config" }),
        binary(#{ name: "schedule", cluster: "hvacThermostat", attribute: #{ id: 32831, type: 16 }, value_on: ["ON", 1], value_off: ["OFF", 0], description: "Enable week schedule", access: "ALL", entity_category: "config" }),
        enum_lookup(#{ name: "work_days", cluster: "hvacThermostat", attribute: #{ id: 32771, type: 48 }, lookup: [["5+2", 0], ["6+1", 1], ["7+0", 2], ["0+7", 3]], description: "Work days used by the week schedule", entity_category: "config" }),
        enum_lookup(#{ name: "sensor_mode", cluster: "hvacThermostat", attribute: #{ id: 32772, type: 48 }, lookup: [["air", 0], ["floor", 1], ["external", 2]], description: "Temperature sensor used for regulation", entity_category: "config" }),
        enum_lookup(#{ name: "schedule_snooze", cluster: "hvacThermostat", attribute: #{ id: 32832, type: 48 }, lookup: [["none", 0], ["3h", 1], ["6h", 2], ["12h", 3], ["day", 4], ["week", 5]], description: "Temporarily pause the week schedule", entity_category: "config" }),
        enum_lookup(#{ name: "control_mode", cluster: "hvacThermostat", attribute: #{ id: 32833, type: 48 }, lookup: [["thermostat", 0], ["power_regulator", 1]], description: "Thermostat or power regulator mode", entity_category: "config" }),
        enum_lookup(#{ name: "theme", cluster: "hvacThermostat", attribute: #{ id: 32836, type: 48 }, lookup: [["dark", 0], ["light", 1]], description: "Display theme", entity_category: "config" }),
        enum_lookup(#{ name: "floor_protection_type", cluster: "hvacThermostat", attribute: #{ id: 32838, type: 48 }, lookup: [["none", 0], ["wood", 1], ["stone", 2], ["custom", 3], ["no_floor_sensor", 4]], description: "Floor type, determines the floor temperature limit", entity_category: "config" }),
        enum_lookup(#{ name: "floor_sensor_type", cluster: "hvacThermostat", attribute: #{ id: 32823, type: 48 }, lookup: [["namron", 0], ["other_brand", 1], ["manual", 2], ["no_sensor", 255]], description: "Type of floor sensor", entity_category: "config" }),
        enum_lookup(#{ name: "external_sensor_type", cluster: "hvacThermostat", attribute: #{ id: 32824, type: 48 }, lookup: [["namron", 0], ["other_brand", 1], ["manual", 2], ["no_sensor", 255]], description: "Type of external sensor", entity_category: "config" }),
        enum_lookup(#{ name: "floor_sensor_brand", cluster: "hvacThermostat", attribute: #{ id: 32860, type: 48 }, lookup: [["ctm_47k", 0], ["elko_10k", 1], ["heatit_10k", 2], ["micromatic_12k", 3], ["sg_12k", 4], ["schneider_10k", 5]], description: "Floor sensor brand (sensor type other_brand)", entity_category: "config" }),
        enum_lookup(#{ name: "external_sensor_brand", cluster: "hvacThermostat", attribute: #{ id: 32861, type: 48 }, lookup: [["ctm_47k", 0], ["elko_10k", 1], ["heatit_10k", 2], ["micromatic_12k", 3], ["sg_12k", 4], ["schneider_10k", 5]], description: "External sensor brand (sensor type other_brand)", entity_category: "config" }),
        enum_lookup(#{ name: "floor_sensor_resistance", cluster: "hvacThermostat", attribute: #{ id: 32862, type: 48 }, lookup: [["6.8k", 0], ["10k", 1], ["12k", 2], ["15k", 3], ["22k", 4], ["33k", 5], ["47k", 6], ["100k", 7]], description: "Floor sensor resistance (sensor type manual)", entity_category: "config" }),
        enum_lookup(#{ name: "external_sensor_resistance", cluster: "hvacThermostat", attribute: #{ id: 32863, type: 48 }, lookup: [["6.8k", 0], ["10k", 1], ["12k", 2], ["15k", 3], ["22k", 4], ["33k", 5], ["47k", 6], ["100k", 7]], description: "External sensor resistance (sensor type manual)", entity_category: "config" }),
        numeric(#{ name: "home_temperature", cluster: "hvacThermostat", attribute: #{ id: 32825, type: 41 }, description: "Setpoint in home mode", unit: "°C", value_min: 5, value_max: 40, value_step: 0.5, scale: 10, entity_category: "config" }),
        numeric(#{ name: "away_temperature", cluster: "hvacThermostat", attribute: #{ id: 32822, type: 41 }, description: "Setpoint in away mode", unit: "°C", value_min: 5, value_max: 40, value_step: 0.5, scale: 10, entity_category: "config" }),
        numeric(#{ name: "sleep_temperature", cluster: "hvacThermostat", attribute: #{ id: 32827, type: 41 }, description: "Setpoint in sleep mode", unit: "°C", value_min: 5, value_max: 40, value_step: 0.5, scale: 10, entity_category: "config" }),
        numeric(#{ name: "holiday_temperature", cluster: "hvacThermostat", attribute: #{ id: 32787, type: 41 }, description: "Setpoint in holiday mode", unit: "°C", value_min: 5, value_max: 40, value_step: 0.5, scale: 100, entity_category: "config" }),
        numeric(#{ name: "floor_temperature_limit", cluster: "hvacThermostat", attribute: #{ id: 32828, type: 41 }, description: "Maximum floor temperature (custom floor protection type)", unit: "°C", value_min: 25, value_max: 40, value_step: 0.5, scale: 10, entity_category: "config" }),
        numeric(#{ name: "hysteresis", cluster: "hvacThermostat", attribute: #{ id: 32837, type: 41 }, description: "Hysteresis", unit: "°C", value_min: 0.5, value_max: 5, value_step: 0.5, scale: 10, entity_category: "config" }),
        numeric(#{ name: "temperature_lower_limit", cluster: "hvacThermostat", attribute: #{ id: 5, type: 41 }, description: "Lowest setpoint that can be selected", unit: "°C", value_min: 5, value_max: 39.5, value_step: 0.5, scale: 100, entity_category: "config" }),
        numeric(#{ name: "temperature_upper_limit", cluster: "hvacThermostat", attribute: #{ id: 4, type: 41 }, description: "Highest setpoint that can be selected", unit: "°C", value_min: 5.5, value_max: 40, value_step: 0.5, scale: 100, entity_category: "config" }),
        numeric(#{ name: "frost_protection_temperature", cluster: "hvacThermostat", attribute: #{ id: 32811, type: 32 }, description: "Frost protection setpoint", unit: "°C", value_min: 5, value_max: 10, value_step: 0.5, scale: 10, entity_category: "config" }),
        numeric(#{ name: "active_backlight", cluster: "hvacThermostat", attribute: #{ id: 32773, type: 32 }, description: "Display brightness when active", unit: "%", value_min: 10, value_max: 100, value_step: 1, entity_category: "config" }),
        numeric(#{ name: "idle_backlight", cluster: "hvacThermostat", attribute: #{ id: 32820, type: 41 }, description: "Display brightness when idle", unit: "%", value_min: 10, value_max: 100, value_step: 1, entity_category: "config" }),
        numeric(#{ name: "screen_on_time", cluster: "hvacThermostat", attribute: #{ id: 32809, type: 48 }, description: "Screen timeout, 0 = always on", unit: "s", value_min: 0, value_max: 60, value_step: 1, entity_category: "config" }),
        numeric(#{ name: "regulator_cycle", cluster: "hvacThermostat", attribute: #{ id: 32775, type: 32 }, description: "Power regulator cycle duration", unit: "min", value_min: 1, value_max: 30, value_step: 1, entity_category: "config" }),
        numeric(#{ name: "regulator_percentage", cluster: "hvacThermostat", attribute: #{ id: 32797, type: 41 }, description: "Heating level in power regulator mode", unit: "%", value_min: 10, value_max: 100, value_step: 10, entity_category: "config" }),
        numeric(#{ name: "curing_time", cluster: "hvacThermostat", attribute: #{ id: 32826, type: 41 }, description: "Floor curing, heating is blocked while curing", unit: "days", value_min: 0, value_max: 40, value_step: 1, entity_category: "config" }),
    ],
});
