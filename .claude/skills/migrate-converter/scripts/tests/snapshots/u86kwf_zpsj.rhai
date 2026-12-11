// Tuya U86KWF-ZPSJ — Environment controller
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "U86KWF-ZPSJ").

device(#{
    zigbee_model: ["HY0080"],
    model: "U86KWF-ZPSJ",
    vendor: "Tuya",
    description: "Environment controller",

    exposes: [
        e::climate().with_setpoint("occupied_heating_setpoint", 5, 30, 0.5, access::ALL).with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_system_mode(["off", "auto", "heat"], access::ALL, "Mode of this device").with_running_state(["idle", "heat", "cool"], access::STATE, "The current running state").with_local_temperature_calibration(-30, 30, 0.1, access::ALL).with_pi_heating_demand(access::STATE),
    ],

    from_zigbee: [fz::thermostat(), fz::fan()],
    to_zigbee: [tz::thermostat_local_temperature(), tz::thermostat_local_temperature_calibration(), tz::thermostat_occupancy(), tz::thermostat_occupied_heating_setpoint(), tz::thermostat_unoccupied_heating_setpoint(), tz::thermostat_occupied_cooling_setpoint(), tz::thermostat_unoccupied_cooling_setpoint(), tz::thermostat_setpoint_raise_lower(), tz::thermostat_remote_sensing(), tz::thermostat_control_sequence_of_operation(), tz::thermostat_system_mode(), tz::thermostat_weekly_schedule(), tz::thermostat_clear_weekly_schedule(), tz::thermostat_relay_status_log(), tz::thermostat_temperature_setpoint_hold(), tz::thermostat_temperature_setpoint_hold_duration(), tz::fan_mode()],

    configure: [
        zcl::bind("hvacThermostat", #{ endpoint: 9 }),
        zcl::bind("hvacFanCtrl", #{ endpoint: 9 }),
        zcl::report("hvacThermostat", "localTemp", 0, 3600, 10, #{ endpoint: 9 }),
        zcl::report("hvacThermostat", "systemMode", 10, 3600, (), #{ endpoint: 9 }),
        zcl::report("hvacThermostat", "occupiedHeatingSetpoint", 0, 3600, 10, #{ endpoint: 9 }),
        zcl::report("hvacThermostat", "unoccupiedHeatingSetpoint", 0, 3600, 10, #{ endpoint: 9 }),
        zcl::report("hvacThermostat", "occupiedCoolingSetpoint", 0, 3600, 10, #{ endpoint: 9 }),
        zcl::report("hvacThermostat", "unoccupiedCoolingSetpoint", 0, 3600, 10, #{ endpoint: 9 }),
        zcl::report("hvacFanCtrl", "fanMode", 0, 3600, 0, #{ endpoint: 9 }),
    ],
});
