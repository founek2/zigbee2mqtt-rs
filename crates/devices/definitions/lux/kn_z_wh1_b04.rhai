// LUX KN-Z-WH1-B04 — KONOz thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/lux.ts, "KN-Z-WH1-B04").

device(#{
    zigbee_model: ["KONOZ"],
    model: "KN-Z-WH1-B04",
    vendor: "LUX",
    description: "KONOz thermostat",

    exposes: [
        e::climate().with_setpoint("occupied_heating_setpoint", 10, 30, 0.05, access::ALL).with_setpoint("occupied_cooling_setpoint", 10, 30, 0.05, access::ALL).with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_system_mode(["off", "heat", "cool"], access::ALL, "Mode of this device").with_running_state(["idle", "heat", "cool"], access::STATE_GET, "The current running state").with_fan_mode(["on", "auto"], access::ALL, "Mode of the fan"),
    ],

    from_zigbee: [fz::battery(), fz::thermostat(), fz::fan(), fz::thermostat_weekly_schedule()],
    to_zigbee: [tz::thermostat_local_temperature(), tz::thermostat_occupancy(), tz::thermostat_occupied_heating_setpoint(), tz::thermostat_occupied_cooling_setpoint(), tz::thermostat_unoccupied_heating_setpoint(), tz::thermostat_setpoint_raise_lower(), tz::thermostat_running_state(), tz::fan_mode(), tz::thermostat_system_mode(), tz::thermostat_weekly_schedule(), tz::thermostat_clear_weekly_schedule(), tz::thermostat_relay_status_log()],

    configure: [
        // endpoint 3, else 1
        zcl::computed(|meta| {
            let id = if meta.device.get_endpoint(3) != () { 3 } else { 1 };
            let o = #{ endpoint: id };
            [
                zcl::bind("genBasic", o), zcl::bind("genIdentify", o), zcl::bind("genPowerCfg", o), zcl::bind("genTime", o), zcl::bind("hvacThermostat", o), zcl::bind("hvacUserInterfaceCfg", o),
                zcl::report("hvacThermostat", "systemMode", 10, 3600, (), o),
                zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, o),
                zcl::read("genPowerCfg", ["batteryVoltage"], o),
                zcl::report("hvacThermostat", "localTemp", 0, 3600, 10, o),
                zcl::report("hvacThermostat", "runningState", 0, 3600, 0, o),
                zcl::report("hvacThermostat", "occupiedHeatingSetpoint", 0, 3600, 10, o),
                zcl::report("hvacThermostat", "occupiedCoolingSetpoint", 0, 3600, 10, o),
                zcl::report("hvacFanCtrl", "fanMode", 0, 3600, 0, o),
            ]
        }),
    ],
});
