// SMaBiT (Bitron Video) AV2010/32 — Wireless wall thermostat with relay
// Port of the zigbee-herdsman-converters definition (src/devices/bitron.ts, "AV2010/32").

device(#{
    zigbee_model: ["AV2010/32", "902010/32"],
    model: "AV2010/32",
    vendor: "SMaBiT (Bitron Video)",
    description: "Wireless wall thermostat with relay",

    // the modes of ctrlSeqeOfOper (2, heating only, by the manual for the dummy device or a value
    // that isn't a number; none while it isn't cached). zigbee2mqtt computes them when it builds
    // the exposes: a change shows after a restart.
    exposes: |device, options| {
        let order = if is_dummy_device(device) { 2 } else {
            cluster_attribute_value(device.get_endpoint(1), "hvacThermostat", "ctrlSeqeOfOper")
        };
        if type_of(order) == "string" { order = js_parse_int(order); }
        if is_number(order) && order.to_float().is_nan() { order = 2; }
        let modes = [];
        if order != () && order >= 2 { modes.push("heat"); }
        if order != () && (order < 2 || order > 3) { modes.push("cool"); }
        [
            e::climate()
                .with_setpoint("occupied_heating_setpoint", 7, 30, 0.5)
                .with_local_temperature()
                .with_system_mode(modes + ["off"])
                .with_running_state(modes + ["idle"])
                .with_local_temperature_calibration()
                .with_control_sequence_of_operation(["heating_only", "cooling_only"], access::ALL),
            e::enum_("keypad_lockout", access::ALL, ["unlock", "lock1", "lock2"]).with_description("Enables/disables physical input on the device"),
            e::composite("hysteresis", "hysteresis", access::ALL)
                .with_feature(e::numeric("low", access::SET))
                .with_feature(e::numeric("high", access::SET))
                .with_description("Set thermostat hysteresis low and high trigger values. (1 = 0.01ºC)"),
            e::battery().with_access(access::STATE_GET),
            e::battery_low(),
        ]
    },

    from_zigbee: [
        fz::thermostat(),
        fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } }),
        fz::hvac_user_interface(),
        #{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let result = #{};
               if msg.data.fourNoksHysteresisHigh != () {
                   if result.hysteresis == () { result.hysteresis = #{}; }
                   result.hysteresis.high = msg.data.fourNoksHysteresisHigh;
               }
               if msg.data.fourNoksHysteresisLow != () {
                   if result.hysteresis == () { result.hysteresis = #{}; }
                   result.hysteresis.low = msg.data.fourNoksHysteresisLow;
               }
               result
           } },
    ],
    to_zigbee: [
        tz::thermostat_control_sequence_of_operation(),
        tz::thermostat_occupied_heating_setpoint(),
        tz::thermostat_occupied_cooling_setpoint(),
        tz::thermostat_local_temperature_calibration(),
        tz::thermostat_local_temperature(),
        tz::thermostat_running_state(),
        tz::thermostat_temperature_display_mode(),
        tz::thermostat_keypad_lockout(),
        tz::thermostat_system_mode(),
        // tz.battery_voltage
        #{ key: ["battery", "voltage"], convert_get: |key, meta| [zcl::read("genPowerCfg", ["batteryVoltage"])] },
        #{ key: ["hysteresis"],
           convert_set: |key, value, meta| {
               let options = #{ manufacturer_code: 0x1071 };
               let actions = [];
               let hysteresis = #{};
               if value.high != () {
                   actions.push(zcl::write("hvacThermostat", [["fourNoksHysteresisHigh", value.high]], options));
                   hysteresis.high = value.high;
               }
               if value.low != () {
                   actions.push(zcl::write("hvacThermostat", [["fourNoksHysteresisLow", value.low]], options));
                   hysteresis.low = value.low;
               }
               #{ actions: actions, state: #{ hysteresis: hysteresis } }
           },
           convert_get: |key, meta| [zcl::read("hvacThermostat", ["fourNoksHysteresisHigh", "fourNoksHysteresisLow"], #{ manufacturer_code: 0x1071 })] },
    ],

    extend: [
        custom_cluster("hvacThermostat", 513, #{ "fourNoksHysteresisHigh": #{ id: 257, type: 33, manufacturer_code: 4209, write: true, max: 65535 }, "fourNoksHysteresisLow": #{ id: 258, type: 33, manufacturer_code: 4209, write: true, max: 65535 } }),
    ],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genIdentify", #{ endpoint: 1 }),
        zcl::bind("genPollCtrl", #{ endpoint: 1 }),
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::bind("hvacUserInterfaceCfg", #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "localTemp", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "occupiedHeatingSetpoint", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "occupiedCoolingSetpoint", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "runningState", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryAlarmState", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryAlarmState"], #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::read("hvacThermostat", ["ctrlSeqeOfOper", "localTemperatureCalibration"], #{ endpoint: 1 }),
        zcl::read("hvacThermostat", ["fourNoksHysteresisHigh", "fourNoksHysteresisLow"], #{ manufacturer_code: 0x1071, endpoint: 1 }),
    ],
});
