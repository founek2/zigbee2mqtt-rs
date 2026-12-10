// OWON PCT504 — HVAC fan coil
// Port of the zigbee-herdsman-converters definition (src/devices/owon.ts, "PCT504").

device(#{
    zigbee_model: ["PCT504", "PCT504-E"],
    model: "PCT504",
    vendor: "OWON",
    description: "HVAC fan coil",

    exposes: [
        e::humidity(),
        e::occupancy(),
        e::climate().with_system_mode(["off", "heat", "cool", "fan_only", "sleep"], access::ALL, "Mode of this device").with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_running_mode(["off", "heat", "cool"], access::STATE_GET, "The current running mode").with_running_state(["idle", "heat", "cool", "fan_only"], access::STATE_GET, "The current running state").with_setpoint("occupied_heating_setpoint", 5, 30, 0.5, access::ALL).with_setpoint("unoccupied_heating_setpoint", 5, 30, 0.5, access::ALL).with_setpoint("occupied_cooling_setpoint", 7, 35, 0.5, access::ALL).with_setpoint("unoccupied_cooling_setpoint", 7, 35, 0.5, access::ALL),
        e::fan().with_state("fan_state").with_modes(["low", "medium", "high", "on", "auto"]),
        e::enum_("programming_operation_mode", access::ALL, ["setpoint", "eco"]).with_description("Controls how programming affects the thermostat. Possible values: setpoint (only use specified setpoint), schedule (follow programmed setpoint schedule), schedule_with_preheat (follow programmed setpoint schedule with pre-heating). Changing this value does not clear programmed schedules."),
        e::enum_("keypad_lockout", access::ALL, ["unlock", "lock1", "lock2"]).with_description("Enables/disables physical input on the device"),
        e::numeric("max_heat_setpoint_limit", access::ALL).with_unit("°C").with_description("Maximum Heating set point limit").with_value_min(5).with_value_max(30).with_value_step(0.5),
        e::numeric("min_heat_setpoint_limit", access::ALL).with_unit("°C").with_description("Minimum Heating set point limit").with_value_min(5).with_value_max(30).with_value_step(0.5),
        e::numeric("max_cool_setpoint_limit", access::ALL).with_unit("°C").with_description("Maximum Cooling set point limit").with_value_min(7).with_value_max(35).with_value_step(0.5),
        e::numeric("min_cool_setpoint_limit", access::ALL).with_unit("°C").with_description("Minimum Cooling point limit").with_value_min(7).with_value_max(35).with_value_step(0.5),
    ],

    from_zigbee: [fz::fan(), fz::thermostat(), fz::humidity(), fz::occupancy(), fz::hvac_user_interface()],
    to_zigbee: [tz::fan_mode(), tz::thermostat_occupied_heating_setpoint(), tz::thermostat_unoccupied_heating_setpoint(), tz::thermostat_occupied_cooling_setpoint(), tz::thermostat_unoccupied_cooling_setpoint(), tz::thermostat_min_heat_setpoint_limit(), tz::thermostat_max_heat_setpoint_limit(), tz::thermostat_min_cool_setpoint_limit(), tz::thermostat_max_cool_setpoint_limit(), tz::thermostat_local_temperature(), tz::thermostat_keypad_lockout(), tz::thermostat_system_mode(), tz::thermostat_running_mode(), tz::thermostat_running_state(), tz::thermostat_programming_operation_mode()],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("genIdentify", #{ endpoint: 1 }),
        zcl::bind("genGroups", #{ endpoint: 1 }),
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::bind("hvacUserInterfaceCfg", #{ endpoint: 1 }),
        zcl::bind("hvacFanCtrl", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("msOccupancySensing", #{ endpoint: 1 }),
        zcl::report("hvacFanCtrl", "fanMode", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "occupiedHeatingSetpoint", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "occupiedCoolingSetpoint", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "localTemp", 60, 600, 0.1, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "systemMode", 10, 3600, (), #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "runningMode", 10, 3600, (), #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "runningState", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("msRelativeHumidity", "measuredValue", 60, 600, 1, #{ endpoint: 1 }),
        zcl::report("hvacUserInterfaceCfg", "keypadLockout", 10, 3600, (), #{ endpoint: 1 }),
        zcl::read("hvacThermostat", ["systemMode", "runningMode", "runningState", "occupiedHeatingSetpoint", "unoccupiedHeatingSetpoint", "occupiedCoolingSetpoint", "unoccupiedCoolingSetpoint", "localTemp", ], #{ endpoint: 1 }),
        zcl::read("msRelativeHumidity", ["measuredValue"], #{ endpoint: 1 }),
        zcl::bind("msOccupancySensing", #{ endpoint: 2 }),
        zcl::report("msOccupancySensing", "occupancy", 1, 600, 1, #{ endpoint: 2 }),
        zcl::read("msOccupancySensing", ["occupancy"], #{ endpoint: 2 }),
    ],
});
