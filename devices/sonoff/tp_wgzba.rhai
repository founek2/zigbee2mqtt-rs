// SONOFF TP-WGZBA — Zigbee thermostat panel
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts). The weekly schedule
// groups, the temporary modes, the external temperature source, the hysteresis, the periods, the
// relay outputs, the NTC probe and the temperature control history are native
// (`vendors/sonoff/thermostat/`), shared with TRV-ZBT.

fn tp_numeric(m) {
    m.cluster = "customSonoffTpWgzba";
    m.entity_category = "config";
    numeric(m)
}

fn tp_binary(m) {
    m.cluster = "customSonoffTpWgzba";
    m.entity_category = "config";
    binary(m)
}

fn brightness(name, attribute, description) {
    tp_numeric(#{
        name: name, attribute: attribute, description: description,
        value_min: 0, value_max: 8, value_step: 1,
    })
}

device(#{
    zigbee_model: ["TP-WGZBA"],
    model: "TP-WGZBA",
    vendor: "SONOFF",
    description: "Zigbee thermostat panel",
    ota: true,

    exposes: [
        e::climate()
            .with_setpoint("occupied_heating_setpoint", 5, 30, 0.5)
            .with_local_temperature()
            .with_local_temperature_calibration(-10, 10, 0.2)
            .with_system_mode(["off", "auto", "heat"], access::ALL, "Mode of the thermostat")
            .with_running_state(["idle", "heat"], access::STATE_GET),
    ],
    from_zigbee: [fz::thermostat()],
    to_zigbee: [
        tz::thermostat_local_temperature(),
        tz::thermostat_local_temperature_calibration(),
        tz::thermostat_occupied_heating_setpoint(),
        tz::thermostat_system_mode(),
        tz::thermostat_running_state(),
    ],

    extend: [
        custom_local_temperature_calibration_range(#{ min: -10, max: 10 }),
        custom_cluster("customSonoffTpWgzba", 0xfc11, #{
            childLock: #{ id: 0x0000, type: "boolean" },
            btPairingBroadcastReq: #{ id: 0x0029, type: "uint8" },
            openWindow: #{ id: 0x6000, type: "boolean" },
            frostProtectionTemperature: #{ id: 0x6002, type: "int16" },
            temporaryMode: #{ id: 0x6014, type: "uint8" },
            temporaryModeTime: #{ id: 0x6015, type: "uint32" },
            temporaryModeTemp: #{ id: 0x6016, type: "int16" },
            weeklyScheduleActiveNum: #{ id: 0x601d, type: "uint8" },
            hvacMessageNotification: #{ id: 0x6030, type: "array" },
            temperatureControlThreshold: #{ id: 0x601f, type: "struct" },
            radarSensitivityLevel: #{ id: 0x6020, type: "uint8" },
            radarDoNotDisturbEnable: #{ id: 0x6021, type: "boolean" },
            radarDoNotDisturbPeriod: #{ id: 0x6022, type: "struct" },
            screenWorkingBrightness: #{ id: 0x6023, type: "uint8" },
            screenStandbyBrightness: #{ id: 0x6024, type: "uint8" },
            screenNightStandbyBrightness: #{ id: 0x6025, type: "uint8" },
            screenNightModeEnable: #{ id: 0x6026, type: "boolean" },
            screenNightModePeriod: #{ id: 0x6027, type: "struct" },
            relayOutputType: #{ id: 0x6028, type: "bitmap8" },
            remoteAttributeLinkage: #{ id: 0x601e, type: "array" },
            currentNtcTemperature: #{ id: 0x6031, type: "int16" },
            overheatProtectionTemperature: #{ id: 0x6032, type: "int16" },
            overheatProtectionEnable: #{ id: 0x6034, type: "boolean" },
            radarEnable: #{ id: 0x6035, type: "boolean" },
        }),
        tp_binary(#{
            name: "child_lock",
            attribute: "childLock",
            description: "Enables/disables physical input on the device",
            value_on: ["LOCK", 0x01],
            value_off: ["UNLOCK", 0x00],
        }),
        tp_binary(#{
            name: "open_window",
            attribute: "openWindow",
            description: "Automatically stops heating when the room temperature drops by more than 1.5°C within 5 minutes.",
            value_on: ["ON", 0x01],
            value_off: ["OFF", 0x00],
        }),
        sonoff::thermostat_hvac_notification("TP-WGZBA"),
        tp_numeric(#{
            name: "frost_protection_temperature",
            attribute: "frostProtectionTemperature",
            description: "The minimum room temperature at which heating automatically turns on in Off mode to prevent pipes from freezing.",
            value_min: 5, value_max: 15, value_step: 0.5, unit: "°C", scale: 100,
        }),
        sonoff::thermostat_weekly_schedule("TP-WGZBA"),
        sonoff::thermostat_read_schedule_on_configure("TP-WGZBA"),
        sonoff::thermostat_temporary_mode("TP-WGZBA"),
        sonoff::remote_temperature_source("TP-WGZBA"),
        sonoff::tp_wgzba_temperature_hysteresis(),
        sonoff::tp_wgzba_relay_output(),
        sonoff::tp_wgzba_ntc_temperature(),
        tp_binary(#{
            name: "ntc_overheat_protection",
            label: "NTC overheat protection",
            attribute: "overheatProtectionEnable",
            description: "Enable or disable NTC overheat protection.",
            value_on: ["ON", 0x01],
            value_off: ["OFF", 0x00],
        }),
        tp_numeric(#{
            name: "ntc_overheat_protection_temperature",
            label: "NTC overheat protection temperature",
            attribute: "overheatProtectionTemperature",
            description: "Temperature threshold at which NTC overheat protection is triggered.",
            value_min: 20, value_max: 50, value_step: 0.5, unit: "°C", scale: 100,
        }),
        tp_binary(#{
            name: "radar_detection",
            attribute: "radarEnable",
            description: "Enable or disable radar presence detection.",
            value_on: ["enable", 0x01],
            value_off: ["disable", 0x00],
        }),
        enum_lookup(#{
            name: "radar_sensitivity",
            lookup: [["low", 0], ["medium", 1], ["high", 2]],
            cluster: "customSonoffTpWgzba",
            attribute: "radarSensitivityLevel",
            entity_category: "config",
            description: "Radar detection sensitivity.",
        }),
        tp_binary(#{
            name: "radar_do_not_disturb",
            attribute: "radarDoNotDisturbEnable",
            description: "Do not wake the screen automatically when presence is detected during the configured period.",
            value_on: ["enable", 0x01],
            value_off: ["disable", 0x00],
        }),
        sonoff::tp_wgzba_time_period(
            "radar_do_not_disturb_period",
            "radarDoNotDisturbPeriod",
            "During the scheduled period, presence detection will not wake the screen automatically.",
        ),
        brightness("standby_brightness", "screenStandbyBrightness", "Screen brightness when the device is idle."),
        brightness("active_brightness", "screenWorkingBrightness", "Screen brightness when the device is active."),
        tp_binary(#{
            name: "night_mode",
            attribute: "screenNightModeEnable",
            description: "Reduce screen brightness during the scheduled period.",
            value_on: ["enable", 0x01],
            value_off: ["disable", 0x00],
        }),
        sonoff::tp_wgzba_time_period(
            "night_mode_period",
            "screenNightModePeriod",
            "Period during which night mode brightness is used.",
        ),
        brightness("night_brightness", "screenNightStandbyBrightness", "Adjusts the screen brightness when the device is in standby during the scheduled period."),
        tp_binary(#{
            name: "bluetooth_pairing",
            attribute: "btPairingBroadcastReq",
            description: "Start or stop Bluetooth pairing broadcast.",
            value_on: ["start", 0x01],
            value_off: ["stop", 0x00],
        }),
        sonoff::thermostat_temperature_control_history("TP-WGZBA"),
        sonoff::tp_wgzba_factory_reset(),
    ],

    configure: [
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::read("hvacThermostat", ["localTemperatureCalibration"], #{ endpoint: 1 }),
        sonoff::read_attributes_in_batches("customSonoffTpWgzba", [
            0x0000, 0x0029, 0x6000, 0x6002, 0x6014, 0x6015, 0x6016, 0x601d, 0x601f, 0x6020, 0x6021, 0x6022, 0x6023, 0x6024, 0x6025, 0x6026,
            0x6027, 0x6028, 0x601e, 0x6031, 0x6032, 0x6034, 0x6035,
        ]),
    ],
});
