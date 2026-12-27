// SONOFF TRV-ZBT — Zigbee thermostatic radiator valve
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts). The weekly schedule
// groups, the temporary modes, the thermostat linkage, the fault code, Bluetooth pairing and the
// temperature control history are native (`vendors/sonoff/thermostat/`), shared with TP-WGZBA.

const CLUSTER = "customSonoffTrvzbt";

fn trvzbt_numeric(m) {
    m.cluster = "customSonoffTrvzbt";
    numeric(m)
}

fn trvzbt_binary(m) {
    m.cluster = "customSonoffTrvzbt";
    binary(m)
}

fn trvzbt_enum(m) {
    m.cluster = "customSonoffTrvzbt";
    enum_lookup(m)
}

device(#{
    zigbee_model: ["TRV-ZBT"],
    model: "TRV-ZBT",
    vendor: "SONOFF",
    description: "Zigbee thermostatic radiator valve",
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
        battery(),
        custom_local_temperature_calibration_range(#{ min: -10, max: 10 }),
        custom_cluster(CLUSTER, 0xfc11, #{
            childLock: #{ id: 0x0000, type: "boolean", write: true },
            faultCode: #{ id: 0x0010, type: "uint32", max: 4294967295 },
            screenDirection: #{ id: 0x0021, type: "uint8", write: true, max: 255 },
            openWindow: #{ id: 0x6000, type: "boolean", write: true },
            frostProtectionTemperature: #{ id: 0x6002, type: "int16", write: true, min: -32768 },
            idleSteps: #{ id: 0x6003, type: "uint16", max: 65535 },
            closingSteps: #{ id: 0x6004, type: "uint16", max: 65535 },
            valveOpeningLimitVoltage: #{ id: 0x6005, type: "uint16", max: 65535 },
            valveClosingLimitVoltage: #{ id: 0x6006, type: "uint16", max: 65535 },
            valveMotorRunningVoltage: #{ id: 0x6007, type: "uint16", max: 65535 },
            valveOpeningDegree: #{ id: 0x600b, type: "uint8", write: true, max: 255 },
            valveClosingDegree: #{ id: 0x600c, type: "uint8", write: true, max: 255 },
            externalTemperatureInput: #{ id: 0x600d, type: "int16", write: true, min: -32768 },
            temperatureSensorSelect: #{ id: 0x600e, type: "uint8", write: true, max: 255 },
            temperatureTriggerOfValveOpening: #{ id: 0x6011, type: "int16", write: true, min: -32768 },
            temperatureControlMode: #{ id: 0x6013, type: "enum8", write: true, max: 255 },
            temporaryMode: #{ id: 0x6014, type: "uint8", write: true, max: 255 },
            temporaryModeTime: #{ id: 0x6015, type: "uint32", write: true, max: 4294967295 },
            temporaryModeTemp: #{ id: 0x6016, type: "int16", write: true, min: -32768 },
            lowBatteryValveState: #{ id: 0x601c, type: "uint8", write: true, max: 255 },
            weeklyScheduleActiveNum: #{ id: 0x601d, type: "uint8", write: true, max: 255 },
            remoteAttributeLinkage: #{ id: 0x601e, type: "array", write: true },
            hvacMessageNotification: #{ id: 0x6030, type: "array" },
            heatPercentageHour: #{ id: 0x6033, type: "uint8", max: 255 },
            motorTravelCalibration: #{ id: 0x6036, type: "boolean", write: true },
            motorTravelCalibrationStatus: #{ id: 0x6037, type: "uint8", max: 255 },
        }, #{
            commands: #{
                readTemperatureControlHistory: #{ id: 0x0e, parameters: [#{ name: "data", type: "list_uint8" }] },
                bluetoothPairing: #{ id: 0x10, parameters: [#{ name: "data", type: "list_uint8" }] },
                scheduleGroup: #{ id: 0x13, parameters: [#{ name: "data", type: "list_uint8" }] },
            },
        }),
        sonoff::trvzbt_fault_code(),
        trvzbt_enum(#{
            name: "screen_direction",
            lookup: [["0", 0], ["90", 1], ["180", 2], ["270", 3]],
            attribute: "screenDirection",
            entity_category: "config",
            description: "Screen direction in degrees",
        }),
        trvzbt_binary(#{
            name: "child_lock",
            attribute: "childLock",
            entity_category: "config",
            description: "Enables/disables physical input on the device",
            value_on: ["LOCK", 0x01],
            value_off: ["UNLOCK", 0x00],
        }),
        trvzbt_binary(#{
            name: "open_window",
            attribute: "openWindow",
            entity_category: "config",
            description: "Automatically turns off the radiator when local temperature drops by more than 1.5°C in 5 minutes.",
            value_on: ["ON", 0x01],
            value_off: ["OFF", 0x00],
        }),
        trvzbt_numeric(#{
            name: "frost_protection_temperature",
            attribute: "frostProtectionTemperature",
            entity_category: "config",
            description: "Minimum temperature at which to automatically turn on the radiator to prevent freezing.",
            value_min: 5, value_max: 15, value_step: 0.5, unit: "°C", scale: 100,
        }),
        without_from_zigbee(trvzbt_enum(#{
            name: "temperature_sensor_select",
            label: "Temperature sensor",
            lookup: [["local_temperature", 0], ["remote_temperature", 1], ["remote_source_offline", 2]],
            attribute: "temperatureSensorSelect",
            description: "Select the temperature source used for control.local_temperature: Uses the built-in sensor.remote_temperature: Uses the external temperature sensor.remote_source_offline: The external sensor is offline, so the device automatically uses the built-in sensor.When the external sensor reconnects, the device reports 0x03 and switches back to the external temperature sensor.",
        })),
        // fzConvert: getSonoffTemperatureSensorSelect, 0x03 (reconnected) is remote_temperature too
        extend(#{ from_zigbee: [#{
            cluster: CLUSTER,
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
        trvzbt_numeric(#{
            name: "external_temperature_input",
            label: "External temperature",
            attribute: "externalTemperatureInput",
            entity_category: "config",
            description: "The value of an external temperature sensor. Note: synchronisation of this value with the external temperature sensor needs to happen outside of Zigbee2MQTT.",
            value_min: 0.0, value_max: 99.9, value_step: 0.1, unit: "°C", scale: 100, precision: 1,
        }),
        trvzbt_numeric(#{ name: "idle_steps", attribute: "idleSteps", entity_category: "diagnostic", description: "Number of steps used for calibration (no-load steps)", access: "STATE_GET" }),
        trvzbt_numeric(#{ name: "closing_steps", attribute: "closingSteps", entity_category: "diagnostic", description: "Number of steps it takes to close the valve", access: "STATE_GET" }),
        trvzbt_numeric(#{ name: "valve_opening_limit_voltage", attribute: "valveOpeningLimitVoltage", entity_category: "diagnostic", description: "Valve opening limit voltage", unit: "mV", access: "STATE_GET" }),
        trvzbt_numeric(#{ name: "valve_closing_limit_voltage", attribute: "valveClosingLimitVoltage", entity_category: "diagnostic", description: "Valve closing limit voltage", unit: "mV", access: "STATE_GET" }),
        trvzbt_numeric(#{ name: "valve_motor_running_voltage", attribute: "valveMotorRunningVoltage", entity_category: "diagnostic", description: "Valve motor running voltage", unit: "mV", access: "STATE_GET" }),
        trvzbt_numeric(#{
            name: "heating_valve_position",
            attribute: "valveOpeningDegree",
            entity_category: "config",
            description: "Valve opening percentage during heating.",
            value_min: 0, value_max: 100, value_step: 1, unit: "%",
        }),
        trvzbt_numeric(#{
            name: "idle_valve_position",
            attribute: "valveClosingDegree",
            entity_category: "config",
            description: "Valve opening percentage when not heating.Recommended: set the heating valve position higher than the idle valve position.",
            value_min: 0, value_max: 100, value_step: 1, unit: "%",
        }),
        trvzbt_numeric(#{
            name: "temperature_accuracy",
            attribute: "temperatureTriggerOfValveOpening",
            entity_category: "config",
            description: "Temperature control accuracy. The range is -0.2 ~ -1°C, with an interval of 0.2, and the default is -1. If the temperature control accuracy is selected as -1°C (default value) and the target temperature is 26 degrees, then TRV-ZBT will close the valve when the room temperature reaches 26 degrees and open the valve at 25 degrees. If -0.4°C is chosen as the temperature control accuracy, then the valve will close when the room temperature reaches 26 degrees and open at 25.6 degrees. ",
            value_min: -1, value_max: -0.2, value_step: 0.2, unit: "°C", scale: 100,
        }),
        trvzbt_binary(#{
            name: "smart_temperature_control",
            attribute: "temperatureControlMode",
            entity_category: "config",
            description: "Enable adaptive valve control using a PID algorithm. When enabled, \"Valve Opening Percentage\" and \"Temperature Accuracy\" are unavailable.",
            value_on: ["ON", 0x02],
            value_off: ["OFF", 0x01],
        }),
        sonoff::thermostat_temporary_mode("TRV-ZBT"),
        trvzbt_enum(#{
            name: "low_battery_valve_state",
            lookup: [["close", 0], ["open_30", 30]],
            attribute: "lowBatteryValveState",
            entity_category: "config",
            description: "Fixed valve opening percentage used when the battery is too low to operate.",
        }),
        sonoff::thermostat_weekly_schedule("TRV-ZBT"),
        sonoff::thermostat_read_schedule_on_configure("TRV-ZBT"),
        sonoff::trvzbt_remote_temperature_linkage(),
        sonoff::thermostat_hvac_notification("TRV-ZBT"),
        trvzbt_numeric(#{
            name: "heat_percentage_hour",
            attribute: "heatPercentageHour",
            entity_category: "diagnostic",
            description: "Heating percentage over the last hour",
            value_min: 0, value_max: 100, value_step: 1, unit: "%",
            access: "STATE_GET",
        }),
        trvzbt_enum(#{
            name: "valve_travel_calibration",
            lookup: [["calibrate", 0x00]],
            attribute: "motorTravelCalibration",
            entity_category: "config",
            description: "Calibrates the valve travel range to ensure accurate opening and closing control.",
        }),
        sonoff::motor_travel_calibration_status(),
        sonoff::trvzbt_bluetooth_pairing(),
        sonoff::thermostat_temperature_control_history("TRV-ZBT"),
    ],

    configure: [
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::report("hvacThermostat", "localTemp", 0, 3600, 50, #{ endpoint: 1 }),
        reporting::thermostat_occupied_heating_setpoint(#{ endpoint: 1 }),
        reporting::thermostat_system_mode(#{ endpoint: 1 }),
        // herdsman logs a failed read and carries on
        zcl::optional(zcl::read("hvacThermostat", [
            "localTemperatureCalibration", "systemMode", "localTemp", "runningState", "occupiedHeatingSetpoint",
        ], #{ endpoint: 1 })),
        sonoff::read_attributes_in_batches(CLUSTER, [
            0x0000, 0x0010, 0x0021, 0x6000, 0x6002, 0x6003, 0x6004, 0x6005, 0x6006, 0x6007, 0x600b, 0x600c, 0x600d, 0x600e, 0x6011, 0x6013,
            0x6014, 0x6015, 0x6016, 0x601c, 0x601d, 0x601e, 0x6033, 0x6037,
        ]),
    ],
});
