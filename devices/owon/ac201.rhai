// OWON AC201 — HVAC controller/IR blaster
// Port of the zigbee-herdsman-converters definition (src/devices/owon.ts, "AC201").

device(#{
    zigbee_model: ["AC201", "AC201P_019E"],
    model: "AC201",
    vendor: "OWON",
    description: "HVAC controller/IR blaster",

    exposes: [
        e::climate().with_system_mode(["off", "heat", "cool", "auto", "dry", "fan_only"], access::ALL, "Mode of this device").with_setpoint("occupied_heating_setpoint", 8, 30, 1, access::ALL).with_setpoint("occupied_cooling_setpoint", 8, 30, 1, access::ALL).with_ac_louver_position(["fully_open", "fully_closed", "half_open", "quarter_open", "three_quarters_open"], access::ALL, "AC louver position of this device").with_local_temperature(access::STATE_GET, "Current temperature measured on the device"),
        e::fan().with_state("fan_state").with_modes(["low", "medium", "high", "on", "auto"]),
    ],

    from_zigbee: [fz::fan(), fz::thermostat()],
    to_zigbee: [tz::fan_mode(), tz::thermostat_system_mode(), tz::thermostat_occupied_heating_setpoint(), tz::thermostat_occupied_cooling_setpoint(), tz::thermostat_ac_louver_position(), tz::thermostat_local_temperature()],

    configure: [
        zcl::bind("hvacFanCtrl", #{ endpoint: 1 }),
        zcl::report("hvacFanCtrl", "fanMode", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "occupiedHeatingSetpoint", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "occupiedHeatingSetpoint", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "localTemp", 60, 600, 0.1, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "systemMode", 10, 3600, (), #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "acLouverPosition", 0, 3600, (), #{ endpoint: 1 }),
    ],
});
