// Leviton RC-2000WH — Omnistat2 wireless thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/leviton.ts, "RC-2000WH").

device(#{
    zigbee_model: ["65A01-1"],
    model: "RC-2000WH",
    vendor: "Leviton",
    description: "Omnistat2 wireless thermostat",

    exposes: [
        e::climate().with_setpoint("occupied_heating_setpoint", 10, 30, 1, access::ALL).with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_system_mode(["off", "auto", "heat", "cool"], access::ALL, "Mode of this device").with_fan_mode(["auto", "on", "smart"], access::ALL, "Mode of the fan").with_setpoint("occupied_cooling_setpoint", 10, 30, 1, access::ALL).with_local_temperature_calibration(-2.5, 2.5, 0.1, access::ALL).with_pi_heating_demand(access::STATE),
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
