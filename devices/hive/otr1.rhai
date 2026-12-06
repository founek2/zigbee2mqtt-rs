// Hive OTR1 — Single channel heating receiver
// Port of the zigbee-herdsman-converters definition (src/devices/hive.ts, "OTR1").

device(#{
    zigbee_model: ["OTR1"],
    model: "OTR1",
    vendor: "Hive",
    description: "Single channel heating receiver",
    disable_default_response: true,

    exposes: [
        e::climate().with_setpoint("occupied_heating_setpoint", 5, 32, 0.5, access::ALL).with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_system_mode(["off", "auto", "heat"], access::ALL, "Mode of this device").with_running_state(["idle", "heat"], access::STATE_GET, "The current running state"),
        e::binary("temperature_setpoint_hold", access::ALL, true, false).with_description("Prevent changes. `false` = run normally. `true` = prevent from making changes. Must be set to `false` when system_mode = off or `true` for heat"),
        e::numeric("temperature_setpoint_hold_duration", access::ALL).with_description("Period in minutes for which the setpoint hold will be active. 65535 = attribute not used. 0 to 360 to match the remote display").with_value_min(0).with_value_max(65535),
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
    ],
});
