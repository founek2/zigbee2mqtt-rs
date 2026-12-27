// Imhotep Creation E-Ctrl — Heater thermostat PH25 and compliant
// Port of the zigbee-herdsman-converters definition (src/devices/imhotepcreation.ts, "E-Ctrl").

device(#{
    zigbee_model: ["E-Ctrl", "RPH E-Ctrl", "RSS E-Ctrl"],
    model: "E-Ctrl",
    vendor: "Imhotep Creation",
    description: "Heater thermostat PH25 and compliant",
    white_label: [
        #{ vendor: "Imhotep Creation", model: "RSS E-Ctrl", description: "Towel heater thermostat THIE (TH ECTRL) and compliant", fingerprint: [#{ model_id: "RSS E-Ctrl" }] },
        #{ vendor: "Imhotep Creation", model: "RPH E-Ctrl", description: "Panel radiant heater thermostat MPHIE (NRPH) and compliant", fingerprint: [#{ model_id: "RPH E-Ctrl" }] },
    ],

    exposes: [
        e::climate().with_system_mode(["off", "heat"], access::ALL, "Mode of this device").with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_setpoint("occupied_heating_setpoint", 5, 30, 0.5, access::ALL),
        e::numeric("min_heat_setpoint_limit", access::ALL).with_unit("°C").with_description("Minimum Heating set point limit").with_value_min(5).with_value_max(30).with_value_step(0.5),
        e::numeric("max_heat_setpoint_limit", access::ALL).with_unit("°C").with_description("Maximum Heating set point limit").with_value_min(5).with_value_max(30).with_value_step(0.5),
        e::occupancy(),
    ],

    from_zigbee: [fz::thermostat(), fz::occupancy()],
    to_zigbee: [tz::thermostat_system_mode(), tz::thermostat_occupied_heating_setpoint(), tz::thermostat_min_heat_setpoint_limit(), tz::thermostat_max_heat_setpoint_limit(), tz::thermostat_local_temperature(), tz::thermostat_setpoint_raise_lower()],

    configure: [
        zcl::bind("hvacThermostat"),
        zcl::bind("msOccupancySensing"),
        zcl::report("hvacThermostat", "systemMode", 10, 3600, ()),
        zcl::report("msOccupancySensing", "occupancy", 0, 3600, 0),
        zcl::report("hvacThermostat", "localTemp", 0, 3600, 10),
        zcl::report("hvacThermostat", "occupiedHeatingSetpoint", 0, 3600, 10),
        zcl::read("hvacThermostat", ["localTemp"]),
        zcl::read("hvacThermostat", ["absMinHeatSetpointLimit"]),
        zcl::read("hvacThermostat", ["absMaxHeatSetpointLimit"]),
        zcl::read("hvacThermostat", ["minHeatSetpointLimit"]),
        zcl::read("hvacThermostat", ["maxHeatSetpointLimit"]),
        zcl::read("hvacThermostat", ["occupiedHeatingSetpoint"]),
        zcl::read("hvacThermostat", ["systemMode"]),
        zcl::read("msOccupancySensing", ["occupancy"]),
    ],
});
