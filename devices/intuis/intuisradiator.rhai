// Intuis intuisradiator — Radiator with nativ and intuis 3.0
// Port of the zigbee-herdsman-converters definition (src/devices/intuis.ts, "intuisradiator").

device(#{
    zigbee_model: ["intuisradiator                 "],
    model: "intuisradiator",
    vendor: "Intuis",
    description: "Radiator with nativ and intuis 3.0",
    multi_endpoint: true,

    exposes: [
        e::climate().with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_setpoint("occupied_heating_setpoint", 7, 28, 0.5, access::ALL).with_setpoint("unoccupied_heating_setpoint", 7, 28, 0.5, access::ALL).with_running_state(["idle", "heat"], access::STATE_GET, "The current running state").with_system_mode(["off", "heat"], access::ALL, "Mode of this device").with_endpoint("1"),
        e::enum_("keypad_lockout", access::ALL, ["unlock", "lock1", "lock2"]).with_description("Enables/disables physical input on the device"),
        e::enum_("temperature_display_mode", access::ALL, ["celsius", "fahrenheit"]).with_description("Controls the temperature unit of the thermostat display."),
    ],

    from_zigbee: [fz::thermostat(), fz::hvac_user_interface()],
    to_zigbee: [tz::thermostat_local_temperature(), tz::thermostat_occupied_heating_setpoint(), tz::thermostat_unoccupied_heating_setpoint(), tz::thermostat_running_state(), tz::thermostat_system_mode(), tz::thermostat_temperature_display_mode(), tz::thermostat_keypad_lockout()],

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["5", 5]] }),
        electricity_meter(#{ cluster: "metering", power: false, status: true, endpoint_names: ["1"] }),
        occupancy(#{ endpoint_names: ["1"] }),
    ],

    configure: [
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::bind("hvacUserInterfaceCfg", #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "localTemp", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "occupiedHeatingSetpoint", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "runningState", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "systemMode", 10, 3600, (), #{ endpoint: 1 }),
        zcl::read("hvacThermostat", ["unoccupiedHeatingSetpoint"], #{ endpoint: 1 }),
        zcl::read("hvacUserInterfaceCfg", ["tempDisplayMode"], #{ endpoint: 1 }),
        zcl::read("hvacUserInterfaceCfg", ["keypadLockout"], #{ endpoint: 1 }),
    ],
});
