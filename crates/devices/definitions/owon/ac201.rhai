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
        reporting::fan_mode(#{ endpoint: 1 }),
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        reporting::thermostat_occupied_heating_setpoint(#{ endpoint: 1 }),
        reporting::thermostat_occupied_heating_setpoint(#{ endpoint: 1 }),
        reporting::thermostat_temperature(#{ endpoint: 1, min: 60, max: 600, change: 0.1 }),
        reporting::thermostat_system_mode(#{ endpoint: 1 }),
        reporting::thermostat_ac_louver_position(#{ endpoint: 1 }),
    ],
});
