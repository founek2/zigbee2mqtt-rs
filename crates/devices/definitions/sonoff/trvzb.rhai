// SONOFF TRVZB — Zigbee thermostatic radiator valve
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts). The weekly schedule
// is `sonoff::weekly_schedule()`; genTime read requests are answered with Unix time
// (`customTimeResponse("1970_UTC")`). herdsman's calibration range only validates writes.

fn trvzb_numeric(m) {
    m.cluster = "customSonoffTrvzb";
    numeric(m)
}

device(#{
    zigbee_model: ["TRVZB"],
    model: "TRVZB",
    vendor: "SONOFF",
    description: "Zigbee thermostatic radiator valve",
    ota: true,

    exposes: [
        e::climate()
            .with_setpoint("occupied_heating_setpoint", 4, 35, 0.5)
            .with_local_temperature()
            .with_local_temperature_calibration(-12.7, 12.7, 0.2)
            .with_system_mode(["off", "auto", "heat"], access::ALL, "Mode of the thermostat")
            .with_running_state(["idle", "heat"], access::STATE_GET),
        e::battery(),
    ],
    from_zigbee: [fz::thermostat(), fz::battery()],
    to_zigbee: [
        tz::thermostat_local_temperature(),
        tz::thermostat_local_temperature_calibration(),
        tz::thermostat_occupied_heating_setpoint(),
        tz::thermostat_system_mode(),
        tz::thermostat_running_state(),
    ],

    extend: [
        custom_local_temperature_calibration_range(#{ min: -12.7, max: 12.7 }),
        custom_cluster("customSonoffTrvzb", 0xfc11, #{
            childLock: #{ id: 0x0000, type: "boolean", write: true },
            tamper: #{ id: 0x2000, type: "uint8", write: true, max: 255 },
            illumination: #{ id: 0x2001, type: "uint8", write: true, max: 255 },
            openWindow: #{ id: 0x6000, type: "boolean", write: true },
            frostProtectionTemperature: #{ id: 0x6002, type: "int16", write: true, min: -32768 },
            idleSteps: #{ id: 0x6003, type: "uint16", write: true, max: 65535 },
            closingSteps: #{ id: 0x6004, type: "uint16", write: true, max: 65535 },
            valveOpeningLimitVoltage: #{ id: 0x6005, type: "uint16", write: true, max: 65535 },
            valveClosingLimitVoltage: #{ id: 0x6006, type: "uint16", write: true, max: 65535 },
            valveMotorRunningVoltage: #{ id: 0x6007, type: "uint16", write: true, max: 65535 },
            valveOpeningDegree: #{ id: 0x600b, type: "uint8", write: true, max: 255 },
            valveClosingDegree: #{ id: 0x600c, type: "uint8", write: true, max: 255 },
            tempAccuracy: #{ id: 0x6011, type: "int16", write: true, min: -32768 },
            temporaryMode: #{ id: 0x6014, type: "uint8", write: true, max: 255 },
            temporaryModeTime: #{ id: 0x6015, type: "uint32", write: true, max: 4294967295 },
            temporaryModeTemp: #{ id: 0x6016, type: "int16", write: true, min: -32768 },
            externalTemperatureInput: #{ id: 0x600d, type: "int16", write: true, min: -32768 },
            temperatureSensorSelect: #{ id: 0x600e, type: "uint8", write: true, max: 255 },
            smartTempControl: #{ id: 0x6017, type: "bitmap8", write: true },
            screenDirection: #{ id: 0x0021, type: "uint8", write: true, max: 255 },
        }),
        without_from_zigbee(trvzb_numeric(#{
            name: "timer_mode_target_temp",
            attribute: "temporaryModeTemp",
            entity_category: "config",
            description: "In timer mode, the temperature can be set to 4-35 ℃.",
            value_min: 4.0, value_max: 35.0, value_step: 0.5, unit: "°C", scale: 100,
        })),
        // fzConvert: 0 (no timer) isn't published
        extend(#{ from_zigbee: [#{
            cluster: "customSonoffTrvzb",
            types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                let v = msg.data.temporaryModeTemp;
                if type_of(v) == "()" || v == 0 { return (); }
                #{ timer_mode_target_temp: v / 100.0 }
            },
        }] }),
        trvzb_numeric(#{
            name: "temporary_mode_duration",
            attribute: "temporaryModeTime",
            entity_category: "config",
            description: "Boost Mode: Sets maximum TRV temperature for up to 180 minutes.Timer Mode: Customizes temperature and duration, up to 24 hours.",
            value_min: 0, value_max: 1440, value_step: 1, unit: "minutes", scale: 60,
        }),
        enum_lookup(#{
            name: "temporary_mode_select",
            label: "Temporary mode ",
            lookup: [["boost", 0], ["timer", 1]],
            cluster: "customSonoffTrvzb",
            attribute: "temporaryMode",
            entity_category: "config",
            description: "Boost mode: Activates maximum TRV temperature for a user-defined duration, enabling rapid heating. Timer Mode: Allows customization of temperature and duration for precise heating control.After the set duration, the system will return to its previous normal mode and temperature.",
        }),
        binary(#{
            name: "child_lock",
            cluster: "customSonoffTrvzb",
            attribute: "childLock",
            entity_category: "config",
            description: "Enables/disables physical input on the device",
            value_on: ["LOCK", 0x01],
            value_off: ["UNLOCK", 0x00],
        }),
        binary(#{
            name: "open_window",
            cluster: "customSonoffTrvzb",
            attribute: "openWindow",
            entity_category: "config",
            description: "Automatically turns off the radiator when local temperature drops by more than 1.5°C in 4.5 minutes.",
            value_on: ["ON", 0x01],
            value_off: ["OFF", 0x00],
        }),
        trvzb_numeric(#{
            name: "frost_protection_temperature",
            attribute: "frostProtectionTemperature",
            entity_category: "config",
            description: "Minimum temperature at which to automatically turn on the radiator, if system mode is off, to prevent pipes freezing.",
            value_min: 4.0, value_max: 35.0, value_step: 0.5, unit: "°C", scale: 100,
        }),
        without_from_zigbee(enum_lookup(#{
            name: "temperature_sensor_select",
            label: "Temperature sensor",
            lookup: [["local_temperature", 0], ["remote_temperature", 1], ["remote_source_offline", 2]],
            cluster: "customSonoffTrvzb",
            attribute: "temperatureSensorSelect",
            description: "Select the temperature source used for control.local_temperature: Uses the built-in sensor.remote_temperature: Uses the external temperature sensor.remote_source_offline: The external sensor is offline, so the device automatically uses the built-in sensor.When the external sensor reconnects, the device reports 0x03 and switches back to the external temperature sensor.",
        })),
        // fzConvert: 0x03 (reconnected) is remote_temperature too
        extend(#{ from_zigbee: [#{
            cluster: "customSonoffTrvzb",
            types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                let v = msg.data.temperatureSensorSelect;
                if type_of(v) == "()" { return (); }
                if v == 0 { return #{ temperature_sensor_select: "local_temperature" }; }
                if v == 1 || v == 3 { return #{ temperature_sensor_select: "remote_temperature" }; }
                if v == 2 { return #{ temperature_sensor_select: "remote_source_offline" }; }
                ()
            },
        }] }),
        trvzb_numeric(#{
            name: "external_temperature_input",
            label: "External temperature",
            attribute: "externalTemperatureInput",
            entity_category: "config",
            description: "The value of an external temperature sensor. Note: synchronisation of this value with the external temperature sensor needs to happen outside of Zigbee2MQTT.",
            value_min: 0.0, value_max: 99.9, value_step: 0.1, unit: "°C", scale: 100, precision: 1,
        }),
        trvzb_numeric(#{ name: "idle_steps", attribute: "idleSteps", entity_category: "diagnostic", description: "Number of steps used for calibration (no-load steps)", access: "STATE_GET" }),
        trvzb_numeric(#{ name: "closing_steps", attribute: "closingSteps", entity_category: "diagnostic", description: "Number of steps it takes to close the valve", access: "STATE_GET" }),
        trvzb_numeric(#{ name: "valve_opening_limit_voltage", attribute: "valveOpeningLimitVoltage", entity_category: "diagnostic", description: "Valve opening limit voltage", unit: "mV", access: "STATE_GET" }),
        trvzb_numeric(#{ name: "valve_closing_limit_voltage", attribute: "valveClosingLimitVoltage", entity_category: "diagnostic", description: "Valve closing limit voltage", unit: "mV", access: "STATE_GET" }),
        trvzb_numeric(#{ name: "valve_motor_running_voltage", attribute: "valveMotorRunningVoltage", entity_category: "diagnostic", description: "Valve motor running voltage", unit: "mV", access: "STATE_GET" }),
        trvzb_numeric(#{
            name: "valve_opening_degree",
            attribute: "valveOpeningDegree",
            entity_category: "config",
            description: "Valve open position (percentage) control. If the opening degree is set to 100%, the valve is fully open when it is opened. If the opening degree is set to 0%, the valve is fully closed when it is opened, and the default value is 100%. Note: only version v1.1.4 or higher is supported.",
            value_min: 0.0, value_max: 100.0, value_step: 1.0, unit: "%",
        }),
        trvzb_numeric(#{
            name: "valve_closing_degree",
            attribute: "valveClosingDegree",
            entity_category: "config",
            description: "Valve closed position (percentage) control. If the closing degree is set to 100%, the valve is fully closed when it is closed. If the closing degree is set to 0%, the valve is fully opened when it is closed, and the default value is 100%. Note: Only version v1.1.4 or higher is supported.",
            value_min: 0.0, value_max: 100.0, value_step: 1.0, unit: "%",
        }),
        trvzb_numeric(#{
            name: "temperature_accuracy",
            attribute: "tempAccuracy",
            entity_category: "config",
            description: "Temperature control accuracy. The range is -0.2 ~ -1°C, with an interval of 0.2, and the default is -1. If the temperature control accuracy is selected as -1°C (default value) and the target temperature is 26 degrees, then TRVZB will close the valve when the room temperature reaches 26 degrees and open the valve at 25 degrees. If -0.4°C is chosen as the temperature control accuracy, then the valve will close when the room temperature reaches 26 degrees and open at 25.6 degrees.Note: Only version v1.3.0 or higher is supported.",
            value_min: -1.0, value_max: -0.2, value_step: 0.2, unit: "°C", scale: 100,
        }),
        sonoff::weekly_schedule(),
        custom_time_response("1970_UTC"),
        binary(#{
            name: "smart_temperature_control",
            cluster: "customSonoffTrvzb",
            attribute: "smartTempControl",
            description: "Enable adaptive valve control using a PID algorithm. When enabled, \"Valve Opening Percentage\" and \"Temperature Accuracy\" are unavailable.",
            access: "ALL",
            value_on: [true, 0x02],
            value_off: [false, 0x00],
        }),
        // featureGates.trvzb_support_screen_orientation
        sonoff::when_firmware(enum_lookup(#{
            name: "screen_orientation",
            label: "Screen orientation",
            lookup: [["standard", 2], ["flipped", 0]],
            cluster: "customSonoffTrvzb",
            attribute: "screenDirection",
            entity_category: "config",
            description: "Select the display orientation.",
        }), "1.4.0", #{ type: "higher", model_id: "TRVZB" }),
    ],

    configure: [
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        reporting::thermostat_temperature(#{ endpoint: 1 }),
        reporting::thermostat_occupied_heating_setpoint(#{ endpoint: 1 }),
        reporting::thermostat_system_mode(#{ endpoint: 1 }),
        zcl::read("hvacThermostat", ["localTemperatureCalibration"], #{ endpoint: 1 }),
        zcl::read("customSonoffTrvzb", [0x0000, 0x6000, 0x6002, 0x6003, 0x6004, 0x6005, 0x6006, 0x6007, 0x600e], #{ endpoint: 1 }),
    ],
});
