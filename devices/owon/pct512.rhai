// OWON PCT512 — Thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/owon.ts, "PCT512").

device(#{
    zigbee_model: ["PCT512"],
    model: "PCT512",
    vendor: "OWON",
    description: "Thermostat",

    exposes: [
        e::climate().with_system_mode(["off", "heat"], access::ALL, "Mode of this device").with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_running_state(["heat", "idle"], access::STATE_GET, "The current running state").with_setpoint("occupied_heating_setpoint", 5, 30, 0.5, access::ALL),
    ],

    from_zigbee: [fz::thermostat()],
    to_zigbee: [tz::thermostat_occupied_heating_setpoint(), tz::thermostat_min_heat_setpoint_limit(), tz::thermostat_max_heat_setpoint_limit(), tz::thermostat_local_temperature(), tz::thermostat_system_mode(), tz::thermostat_running_state()],

    extend: [
        occupancy(),
        humidity(),
    ],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("genIdentify", #{ endpoint: 1 }),
        zcl::bind("genGroups", #{ endpoint: 1 }),
        zcl::bind("genScenes", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::bind("msRelativeHumidity", #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "occupiedHeatingSetpoint", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "localTemp", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("msRelativeHumidity", "measuredValue", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "systemMode", 0, 3600, (), #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "runningState", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::read("hvacThermostat", ["systemMode", "runningState", "occupiedHeatingSetpoint", "localTemp"], #{ endpoint: 1 }),
        zcl::read("msRelativeHumidity", ["measuredValue"], #{ endpoint: 1 }),
    ],
});
