// Hive SLR2c — Dual channel heating and hot water thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/hive.ts, "SLR2c").

device(#{
    zigbee_model: ["SLR2c", "SLR2d"],
    model: "SLR2c",
    vendor: "Hive",
    description: "Dual channel heating and hot water thermostat",
    disable_default_response: true,
    white_label: [
        #{ vendor: "Hive", model: "SLR2d", fingerprint: [#{ model_id: "SLR2d" }] },
    ],
    endpoints: #{ heat: 5, water: 6 },
    multi_endpoint: true,

    exposes: [
        e::climate().with_setpoint("occupied_heating_setpoint", 5, 32, 0.5, access::ALL).with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_system_mode(["off", "auto", "heat"], access::ALL, "Mode of this device").with_running_state(["idle", "heat"], access::STATE_GET, "The current running state").with_endpoint("heat"),
        e::binary("temperature_setpoint_hold", access::ALL, true, false).with_description("Prevent changes. `false` = run normally. `true` = prevent from making changes. Must be set to `false` when system_mode = off or `true` for heat").with_endpoint("heat"),
        e::numeric("temperature_setpoint_hold_duration", access::ALL).with_description("Period in minutes for which the setpoint hold will be active. 65535 = attribute not used. 0 to 360 to match the remote display").with_value_min(0).with_value_max(65535).with_endpoint("heat"),
        e::climate().with_setpoint("occupied_heating_setpoint", 22, 22, 1, access::ALL).with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_system_mode(["off", "auto", "heat", "emergency_heating"], access::ALL, "Mode of this device").with_running_state(["idle", "heat"], access::STATE_GET, "The current running state").with_endpoint("water"),
        e::binary("temperature_setpoint_hold", access::ALL, true, false).with_description("Prevent changes. `false` = run normally. `true` = prevent from making changes. Must be set to `false` when system_mode = off or `true` for heat").with_endpoint("water"),
        e::numeric("temperature_setpoint_hold_duration", access::ALL).with_description("Period in minutes for which the setpoint hold will be active. 65535 = attribute not used. 0 to 360 to match the remote display").with_value_min(0).with_value_max(65535).with_endpoint("water"),
    ],

    from_zigbee: [fz::thermostat(), fz::thermostat_weekly_schedule()],
    to_zigbee: [tz::thermostat_local_temperature(), tz::thermostat_system_mode(), tz::thermostat_running_state(), tz::thermostat_occupied_heating_setpoint(), tz::thermostat_control_sequence_of_operation(), tz::thermostat_weekly_schedule(), tz::thermostat_clear_weekly_schedule(), tz::thermostat_temperature_setpoint_hold(), tz::thermostat_temperature_setpoint_hold_duration()],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 5 }),
        zcl::bind("genIdentify", #{ endpoint: 5 }),
        zcl::bind("genAlarms", #{ endpoint: 5 }),
        zcl::bind("genTime", #{ endpoint: 5 }),
        zcl::bind("hvacThermostat", #{ endpoint: 5 }),
        zcl::report("hvacThermostat", "localTemp", 0, 3600, 10, #{ endpoint: 5 }),
        zcl::report("hvacThermostat", "runningState", 0, 3600, 0, #{ endpoint: 5 }),
        zcl::report("hvacThermostat", "systemMode", 10, 3600, (), #{ endpoint: 5 }),
        zcl::report("hvacThermostat", "occupiedHeatingSetpoint", 0, 3600, 10, #{ endpoint: 5 }),
        zcl::report("hvacThermostat", "tempSetpointHold", 0, 3600, 0, #{ endpoint: 5 }),
        zcl::report("hvacThermostat", "tempSetpointHoldDuration", 0, 3600, 10, #{ endpoint: 5 }),
        zcl::bind("genBasic", #{ endpoint: 6 }),
        zcl::bind("genIdentify", #{ endpoint: 6 }),
        zcl::bind("genAlarms", #{ endpoint: 6 }),
        zcl::bind("genTime", #{ endpoint: 6 }),
        zcl::bind("hvacThermostat", #{ endpoint: 6 }),
        zcl::report("hvacThermostat", "localTemp", 0, 3600, 10, #{ endpoint: 6 }),
        zcl::report("hvacThermostat", "runningState", 0, 3600, 0, #{ endpoint: 6 }),
        zcl::report("hvacThermostat", "systemMode", 10, 3600, (), #{ endpoint: 6 }),
        zcl::report("hvacThermostat", "occupiedHeatingSetpoint", 0, 3600, 10, #{ endpoint: 6 }),
        zcl::report("hvacThermostat", "tempSetpointHold", 0, 3600, 0, #{ endpoint: 6 }),
        zcl::report("hvacThermostat", "tempSetpointHoldDuration", 0, 3600, 10, #{ endpoint: 6 }),
    ],
});
