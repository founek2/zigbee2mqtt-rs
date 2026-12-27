// Zen Zen-01-W — Thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/zen.ts, "Zen-01-W").

device(#{
    zigbee_model: ["Zen-01"],
    model: "Zen-01-W",
    vendor: "Zen",
    description: "Thermostat",
    ota: true,

    exposes: [
        e::climate().with_setpoint("occupied_heating_setpoint", 10, 30, 0.5, access::ALL).with_setpoint("occupied_cooling_setpoint", 10, 31, 0.5, access::ALL).with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_system_mode(["off", "auto", "heat", "cool", "emergency_heating"], access::ALL, "Mode of this device").with_running_state(["idle", "heat", "cool"], access::STATE_GET, "The current running state").with_local_temperature_calibration(-2.5, 2.5, 0.1, access::ALL).with_fan_mode(["auto", "on"], access::ALL, "Mode of the fan"),
        e::battery_voltage(),
    ],

    from_zigbee: [fz::battery(), fz::thermostat(), fz::fan()],
    to_zigbee: [tz::thermostat_local_temperature(), tz::thermostat_local_temperature_calibration(), tz::thermostat_occupancy(), tz::thermostat_occupied_heating_setpoint(), tz::thermostat_occupied_cooling_setpoint(), tz::thermostat_unoccupied_heating_setpoint(), tz::thermostat_setpoint_raise_lower(), tz::thermostat_running_state(), tz::thermostat_remote_sensing(), tz::thermostat_control_sequence_of_operation(), tz::thermostat_system_mode(), tz::thermostat_weekly_schedule(), tz::thermostat_clear_weekly_schedule(), tz::thermostat_relay_status_log(), tz::thermostat_keypad_lockout(), tz::fan_mode()],

    configure: [
        // endpoint 3, else 1
        zcl::computed(|meta| {
            let id = if meta.device.get_endpoint(3) != () { 3 } else { 1 };
            let o = #{ endpoint: id };
            [
                zcl::bind("genBasic", o), zcl::bind("genIdentify", o), zcl::bind("genPowerCfg", o), zcl::bind("genTime", o), zcl::bind("hvacThermostat", o), zcl::bind("hvacUserInterfaceCfg", o), zcl::bind("hvacFanCtrl", o),
                zcl::report("hvacThermostat", "systemMode", 10, 3600, (), o),
                zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, o),
                zcl::read("genPowerCfg", ["batteryVoltage"], o),
                zcl::report("hvacThermostat", "localTemp", 0, 3600, 10, o),
                zcl::report("hvacThermostat", "runningState", 0, 3600, 0, o),
                zcl::report("hvacThermostat", "occupiedHeatingSetpoint", 0, 3600, 10, o),
                zcl::report("hvacFanCtrl", "fanMode", 0, 3600, 0, o),
            ]
        }),
    ],
});
