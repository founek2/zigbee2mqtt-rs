// Acova ALCANTARA3 — Alcantara 3 heater
// Port of the zigbee-herdsman-converters definition (src/devices/acova.ts, "ALCANTARA3").

device(#{
    zigbee_model: ["ALCANTARA3"],
    model: "ALCANTARA3",
    vendor: "Acova",
    description: "Alcantara 3 heater",

    exposes: [
        e::climate().with_setpoint("occupied_heating_setpoint", 7, 28, 0.5, access::ALL).with_setpoint("unoccupied_heating_setpoint", 7, 28, 0.5, access::ALL).with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_system_mode(["off", "heat"], access::ALL, "Mode of this device").with_running_state(["idle", "heat"], access::STATE_GET, "The current running state"),
        e::numeric("power_apparent", access::STATE).with_unit("VA").with_description("Instantaneous measured apparent power"),
    ],

    from_zigbee: [fz::thermostat(), fz::hvac_user_interface(), fz::electrical_measurement()],
    to_zigbee: [tz::thermostat_local_temperature(), tz::thermostat_system_mode(), tz::thermostat_occupied_heating_setpoint(), tz::thermostat_unoccupied_heating_setpoint(), tz::thermostat_running_state()],

    extend: [
        extend(#{
            options: [e::numeric("power_apparent_poll_interval", access::SET).with_description("The device does not report power_apparent by itself, so it is polled. Default is 60 seconds, set to -1 to disable.").with_value_min(-1)],
            poll: #{ interval: 60, option: "power_apparent_poll_interval", actions: [
                zcl::read("haElectricalMeasurement", ["apparentPower"], #{ endpoint: 1 }),
            ] },
        }),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "localTemp", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "runningState", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "occupiedHeatingSetpoint", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "unoccupiedHeatingSetpoint", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "apparentPower", 5, 3600, 1, #{ endpoint: 1 }),
    ],
});
