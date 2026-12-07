// Atlantic Group 100042838900 — Thermor Equateur 5 electric radiator
// Port of the zigbee-herdsman-converters definition (src/devices/atlantic.ts, "100042838900").

device(#{
    zigbee_model: ["100042838900", "100042838900 "],
    model: "100042838900",
    vendor: "Atlantic Group",
    description: "Thermor Equateur 5 electric radiator",

    exposes: [
        e::climate().with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_setpoint("occupied_heating_setpoint", 7, 28, 0.5, access::ALL).with_system_mode(["off", "heat"], access::ALL, "Mode of this device"),
        e::occupancy(),
        e::energy().with_access(access::STATE_GET),
    ],

    from_zigbee: [fz::thermostat(), fz::occupancy(), fz::metering()],
    to_zigbee: [tz::thermostat_local_temperature(), tz::thermostat_occupied_heating_setpoint(), tz::thermostat_system_mode(), tz::currentsummdelivered()],

    configure: [
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::bind("msOccupancySensing", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "localTemp", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "occupiedHeatingSetpoint", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "systemMode", 10, 3600, (), #{ endpoint: 1 }),
        zcl::report("msOccupancySensing", "occupancy", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("seMetering", "currentSummDelivered", 5, 3600, 257, #{ endpoint: 1 }),
        zcl::save_attributes("seMetering", #{ multiplier: 1, divisor: 1000 }, #{ endpoint: 1 }),
    ],
});
