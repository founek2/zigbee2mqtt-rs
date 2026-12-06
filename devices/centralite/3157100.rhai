// Centralite 3157100 — 3-Series pearl touch thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/centralite.ts, "3157100").

device(#{
    fingerprint: [
        #{ model_id: "3157100", manufacturer_name: "Centralite" },
        #{ model_id: "3157100-E", manufacturer_name: "Centralite" },
    ],
    model: "3157100",
    vendor: "Centralite",
    description: "3-Series pearl touch thermostat",

    exposes: [
        e::battery(),
        e::binary("temperature_setpoint_hold", access::ALL, true, false).with_description("Prevent changes. `false` = run normally. `true` = prevent from making changes."),
        e::climate().with_setpoint("occupied_heating_setpoint", 7, 30, 1, access::ALL).with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_system_mode(["off", "heat", "cool", "emergency_heating"], access::ALL, "Mode of this device").with_running_state(["idle", "heat", "cool", "fan_only"], access::STATE_GET, "The current running state").with_fan_mode(["auto", "on"], access::ALL, "Mode of the fan").with_setpoint("occupied_cooling_setpoint", 7, 30, 1, access::ALL).with_local_temperature_calibration(-2.5, 2.5, 0.1, access::ALL),
    ],

    from_zigbee: [fz::battery(#{ voltage_to_percentage: "3V_1500_2800" }), fz::thermostat(), fz::fan()],
    to_zigbee: [tz::thermostat_local_temperature(), tz::thermostat_local_temperature_calibration(), tz::thermostat_occupied_heating_setpoint(), tz::thermostat_occupied_cooling_setpoint(), tz::thermostat_setpoint_raise_lower(), tz::thermostat_remote_sensing(), tz::thermostat_control_sequence_of_operation(), tz::thermostat_system_mode(), tz::thermostat_relay_status_log(), tz::fan_mode(), tz::thermostat_running_state(), tz::thermostat_temperature_setpoint_hold()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::bind("hvacFanCtrl", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "runningState", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "localTemp", 0, 3600, 10, #{ endpoint: 1 }),
        zcl::report("hvacFanCtrl", "fanMode", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "tempSetpointHold", 0, 3600, 0, #{ endpoint: 1 }),
    ],
});
