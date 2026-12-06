// Purmo/Radson Yali Parada Plus — Electric oil-filled radiator
// Port of the zigbee-herdsman-converters definition (src/devices/purmo.ts, "Yali Parada Plus").

device(#{
    fingerprint: [
        #{ model_id: "PUMM01102", manufacturer_name: "computime" },
    ],
    model: "Yali Parada Plus",
    vendor: "Purmo/Radson",
    description: "Electric oil-filled radiator",
    white_label: [
        #{ vendor: "Purmo/Radson", model: "Yali Digital Plus" },
        #{ vendor: "LVI", model: "Yali Digital Plus" },
    ],

    exposes: [
        e::climate().with_setpoint("occupied_heating_setpoint", 5, 30, 0.5, access::ALL).with_setpoint("unoccupied_heating_setpoint", 5, 30, 0.5, access::ALL).with_system_mode(["heat", "off"], access::ALL, "Mode of this device").with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_local_temperature_calibration(-2.5, 2.5, 0.1, access::ALL).with_running_state(["idle", "heat"], access::STATE_GET, "The current running state").with_running_mode(["off", "heat"], access::STATE_GET, "The current running mode"),
        e::numeric("max_heat_setpoint_limit", access::ALL).with_unit("°C").with_description("Maximum Heating set point limit").with_value_min(5).with_value_max(30).with_value_step(0.5),
        e::enum_("keypad_lockout", access::ALL, ["unlock", "lock1", "lock2"]).with_description("Enables/disables physical input on the device"),
    ],

    from_zigbee: [fz::thermostat(), fz::hvac_user_interface()],
    to_zigbee: [tz::thermostat_occupancy(), tz::thermostat_local_temperature(), tz::thermostat_occupied_heating_setpoint(), tz::thermostat_unoccupied_heating_setpoint(), tz::thermostat_system_mode(), tz::thermostat_running_mode(), tz::thermostat_running_state(), tz::thermostat_max_heat_setpoint_limit(), tz::thermostat_local_temperature_calibration(), tz::thermostat_keypad_lockout()],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("genIdentify", #{ endpoint: 1 }),
        zcl::bind("genTime", #{ endpoint: 1 }),
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::bind("hvacUserInterfaceCfg", #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "systemMode", 10, 3600, (), #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "localTemp", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "runningState", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "runningMode", 10, 3600, (), #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "occupiedHeatingSetpoint", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "unoccupiedHeatingSetpoint", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "occupancy", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "localTemperatureCalibration", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::read("hvacUserInterfaceCfg", ["keypadLockout"], #{ endpoint: 1 }),
        zcl::set_power_source("Mains (single phase)"),
    ],
});
