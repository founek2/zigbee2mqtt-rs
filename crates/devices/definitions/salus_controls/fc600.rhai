// Salus Controls FC600 — Fan coil thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/salus_controls.ts, "FC600").

device(#{
    zigbee_model: ["FC600", "FC600NH"],
    model: "FC600",
    vendor: "Salus Controls",
    description: "Fan coil thermostat",
    white_label: [
        #{ vendor: "Salus Controls", model: "FC600NH", description: "Fan coil thermostat", fingerprint: [#{ model_id: "FC600NH" }] },
    ],
    ota: true,

    exposes: [
        e::climate().with_setpoint("occupied_heating_setpoint", 5, 40, 0.5, access::ALL).with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_system_mode(["off", "heat", "cool", "auto"], access::ALL, "Mode of this device").with_running_mode(["off", "cool", "heat"], access::STATE_GET, "The current running mode").with_running_state(["idle", "heat", "cool"], access::STATE_GET, "The current running state").with_local_temperature_calibration(-3, 3, 0.5, access::ALL).with_fan_mode(["off", "low", "medium", "high", "auto"], access::ALL, "Mode of the fan"),
        e::enum_("keypad_lockout", access::ALL, ["unlock", "lock1", "lock2"]).with_description("Enables/disables physical input on the device"),
    ],

    from_zigbee: [fz::thermostat(), fz::fan()],
    to_zigbee: [tz::thermostat_local_temperature(), tz::thermostat_local_temperature_calibration(), tz::thermostat_occupancy(), tz::thermostat_occupied_heating_setpoint(), tz::thermostat_unoccupied_heating_setpoint(), tz::thermostat_setpoint_raise_lower(), tz::thermostat_control_sequence_of_operation(), tz::thermostat_system_mode(), tz::thermostat_running_mode(), tz::thermostat_weekly_schedule(), tz::thermostat_clear_weekly_schedule(), tz::thermostat_relay_status_log(), tz::thermostat_running_state(), tz::thermostat_keypad_lockout(), tz::fan_mode()],

    extend: [
        custom_cluster("manuSpecificSalus", 64516, #{ "frostSetpoint": #{ id: 0, type: 41, write: true, min: -32768 }, "minFrostSetpoint": #{ id: 1, type: 41, write: true, min: -32768 }, "maxFrostSetpoint": #{ id: 2, type: 41, write: true, min: -32768 }, "timeDisplayFormat": #{ id: 3, type: 16, write: true }, "attr4": #{ id: 4, type: 33, write: true, max: 65535 }, "attr5": #{ id: 5, type: 32, write: true, max: 255 }, "attr6": #{ id: 6, type: 33, write: true, max: 65535 }, "attr7": #{ id: 7, type: 32, write: true, max: 255 }, "autoCoolingSetpoint": #{ id: 8, type: 41, write: true, min: -32768 }, "autoHeatingSetpoint": #{ id: 9, type: 41, write: true, min: -32768 }, "holdType": #{ id: 10, type: 32, write: true, max: 255 }, "shortCycleProtection": #{ id: 11, type: 33, write: true, max: 65535 }, "coolingFanDelay": #{ id: 12, type: 33, write: true, max: 65535 }, "ruleCoolingSetpoint": #{ id: 13, type: 41, write: true, min: -32768 }, "ruleHeatingSetpoint": #{ id: 14, type: 41, write: true, min: -32768 }, "attr15": #{ id: 15, type: 16, write: true } }, #{ manufacturer_code: 4216, commands: #{ "resetDevice": #{ id: 1, parameters: [] } } }),
        enum_lookup(#{ name: "preset", lookup: [["schedule", 0], ["temporary_override", 1], ["permanent_override", 2], ["standby", 7], ["eco", 10]], cluster: "manuSpecificSalus", attribute: "holdType", description: "Operation mode", reporting: #{ min: 0, max: 3600, change: 0 } }),
    ],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 9 }),
        zcl::bind("genTime", #{ endpoint: 9 }),
        zcl::bind("hvacThermostat", #{ endpoint: 9 }),
        zcl::bind("hvacFanCtrl", #{ endpoint: 9 }),
        zcl::bind("hvacUserInterfaceCfg", #{ endpoint: 9 }),
        reporting::thermostat_temperature(#{ endpoint: 9 }),
        reporting::thermostat_occupied_heating_setpoint(#{ endpoint: 9 }),
        reporting::thermostat_system_mode(#{ endpoint: 9 }),
        reporting::fan_mode(#{ endpoint: 9 }),
        reporting::thermostat_running_mode(#{ endpoint: 9 }),
        reporting::thermostat_running_state(#{ endpoint: 9 }),
    ],
});
