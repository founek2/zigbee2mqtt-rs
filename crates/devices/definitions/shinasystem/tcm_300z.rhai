// ShinaSystem TCM-300Z — SiHAS Zigbee thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/shinasystem.ts, "TCM-300Z").

device(#{
    zigbee_model: ["TCM-300Z"],
    model: "TCM-300Z",
    vendor: "ShinaSystem",
    description: "SiHAS Zigbee thermostat",
    ota: true,

    exposes: [
        e::climate().with_system_mode(["off", "heat", "cool"], access::ALL, "Mode of this device").with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_setpoint("occupied_heating_setpoint", 10, 70, 0.5, access::ALL).with_setpoint("occupied_cooling_setpoint", 10, 70, 0.5, access::ALL),
        e::enum_("keypad_lockout", access::ALL, ["unlock", "lock1", "lock2", "lock3"]).with_description("Enables or disables the device’s buttons.  Lock1 locks the temperature setting and the cooling/heating mode button input.  Lock2 locks the power button input.  Lock3 locks all button inputs."),
    ],

    from_zigbee: [fz::thermostat(), fz::hvac_user_interface()],
    to_zigbee: [tz::thermostat_system_mode(), tz::thermostat_occupied_heating_setpoint(), tz::thermostat_occupied_cooling_setpoint(), tz::thermostat_local_temperature(), tz::thermostat_keypad_lockout()],

    configure: [
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::bind("hvacUserInterfaceCfg", #{ endpoint: 1 }),
        reporting::thermostat_occupied_heating_setpoint(#{ endpoint: 1 }),
        reporting::thermostat_occupied_cooling_setpoint(#{ endpoint: 1 }),
        reporting::thermostat_temperature(#{ endpoint: 1, min: 10, max: 600, change: 0.1 }),
        reporting::thermostat_system_mode(#{ endpoint: 1, min: 0, max: 600 }),
        reporting::thermostat_keypad_lock_mode(#{ endpoint: 1, min: 0, max: 600 }),
        zcl::read("hvacThermostat", ["systemMode", "occupiedHeatingSetpoint", "occupiedCoolingSetpoint", "localTemp"], #{ endpoint: 1 }),
        zcl::read("hvacUserInterfaceCfg", ["keypadLockout"], #{ endpoint: 1 }),
    ],
});
