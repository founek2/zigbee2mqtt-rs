// DEVI 140F1170 — DEVIreg InControl floor heating thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/danfoss.ts, "140F1170").

device(#{
    zigbee_model: ["devi_f"],
    model: "140F1170",
    vendor: "DEVI",
    description: "DEVIreg InControl floor heating thermostat",
    ota: true,

    exposes: [
        e::climate().with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_setpoint("occupied_heating_setpoint", 5, 30, 0.5, access::ALL).with_system_mode(["heat"], access::ALL, "Mode of this device").with_running_state(["idle", "heat"], access::STATE, "The current running state").with_local_temperature_calibration(-12.8, 12.7, 0.1, access::ALL),
        e::numeric("floor_temperature", access::STATE).with_unit("°C").with_description("Floor temperature"),
        e::numeric("room_temperature", access::STATE).with_unit("°C").with_description("Room temperature from optional external sensor"),
        e::enum_("keypad_lockout", access::ALL, ["unlock", "lock1", "lock2"]).with_description("Enables/disables physical input on the device"),
    ],

    from_zigbee: [#{ cluster: "hvacThermostat", types: ["attributeReport", "readResponse"], convert: |msg, meta| { let result = fz::thermostat().convert(msg, meta); if result == () { result = #{}; } if result.local_temperature != () { result.floor_temperature = result.local_temperature; } let t = if result.local_temperature != () { result.local_temperature } else { meta.state.local_temperature }; let sp = if result.occupied_heating_setpoint != () { result.occupied_heating_setpoint } else { meta.state.occupied_heating_setpoint }; if t != () && sp != () { result.running_state = if t < sp { "heat" } else { "idle" }; } result } }, fz::hvac_user_interface(), #{ cluster: "msTemperatureMeasurement", types: ["attributeReport", "readResponse"], convert: |msg, meta| { let v = msg.data.measuredValue; if v != () { #{ room_temperature: if v != -32768 { precision_round(v, 2) / 100.0 } else { () } } } } }],
    to_zigbee: [#{ key: ["occupied_heating_setpoint"], convert_set: |key, value, meta| { assert_number(value, key); let actions = []; if value < 15 { actions += [zcl::write("hvacThermostat", "occupiedHeatingSetpoint", "int16", 1500), zcl::wait(3000)]; } actions.push(zcl::write("hvacThermostat", "occupiedHeatingSetpoint", "int16", math_round(value * 100))); #{ actions: actions, state: #{ occupied_heating_setpoint: value } } }, convert_get: |key, meta| [zcl::read("hvacThermostat", ["occupiedHeatingSetpoint"])] }, tz::thermostat_local_temperature(), tz::thermostat_local_temperature_calibration(), tz::thermostat_system_mode(), tz::thermostat_min_heat_setpoint_limit(), tz::thermostat_max_heat_setpoint_limit(), tz::thermostat_keypad_lockout()],

    configure: [
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::bind("hvacUserInterfaceCfg", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "localTemp", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "occupiedHeatingSetpoint", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacUserInterfaceCfg", "keypadLockout", 10, 3600, (), #{ endpoint: 1 }),
        zcl::optional(zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 })),
        zcl::read("hvacThermostat", ["localTemp", "occupiedHeatingSetpoint", "systemMode", "minHeatSetpointLimit", "maxHeatSetpointLimit"], #{ endpoint: 1 }),
        zcl::read("hvacUserInterfaceCfg", ["keypadLockout"], #{ endpoint: 1 }),
    ],
});
