// SONOFF TRV-ZBL — Zigbee thermostatic radiator valve
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts). The climate is
// `m.thermostat` (`thermostat(#{..})`); the weekly schedule groups, the temporary mode, the
// external temperature source, the thermostat linkage and the fault code are native
// (`vendors/sonoff/thermostat/`), shared with TRV-ZBT.

import "local";

const CLUSTER = "customSonoffTrvzbt";

device(#{
    zigbee_model: ["TRV-ZBL"],
    model: "TRV-ZBL",
    vendor: "SONOFF",
    description: "Zigbee thermostatic radiator valve",
    ota: true,

    extend: [
        thermostat(#{
            local_temperature: #{ configure: #{ reporting: #{ min: 0, max: "1_HOUR", change: 50 } } },
            local_temperature_calibration: #{
                values: #{ min: -10, max: 10, step: 0.2 },
                configure: #{ reporting: false },
            },
            setpoints: #{
                values: #{ occupiedHeatingSetpoint: #{ min: 5, max: 30, step: 0.5 } },
                configure: #{ reporting: #{ min: 0, max: "1_HOUR", change: 10 } },
            },
            system_mode: #{
                values: ["off", "auto", "heat"],
                configure: #{ reporting: #{ min: 10, max: "1_HOUR", change: 0 } },
            },
            running_state: #{ values: ["idle", "heat"], configure: #{ reporting: false } },
        }),
        battery(#{ percentage_reporting: false }),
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
                scheduleGroup: #{ id: 0x13, parameters: [#{ name: "data", type: "list_uint8" }] },
            },
        }),
        sonoff::trvzbt_fault_code(),
        local::trvzbt_enum(#{
            name: "screen_orientation",
            label: "Screen orientation",
            lookup: [["standard", 0], ["flipped", 2]],
            attribute: "screenDirection",
            entity_category: "config",
            description: "Select the display orientation.",
        }),
        local::trvzbt_binary(#{
            name: "child_lock",
            attribute: "childLock",
            entity_category: "config",
            description: "Enables/disables physical input on the device",
            value_on: ["LOCK", 0x01],
            value_off: ["UNLOCK", 0x00],
        }),
        local::trvzbt_binary(#{
            name: "open_window",
            attribute: "openWindow",
            entity_category: "config",
            description: "Automatically turns off the radiator when local temperature drops by more than 1.5°C in 5 minutes.",
            value_on: ["ON", 0x01],
            value_off: ["OFF", 0x00],
        }),
        local::trvzbt_numeric(#{
            name: "frost_protection_temperature",
            attribute: "frostProtectionTemperature",
            entity_category: "config",
            description: "Minimum temperature at which to automatically turn on the radiator to prevent freezing.",
            value_min: 5, value_max: 15, value_step: 0.5, unit: "°C", scale: 100,
        }),
        sonoff::remote_temperature_source("TRV-ZBT"),
        local::trvzbt_numeric(#{ name: "idle_steps", attribute: "idleSteps", entity_category: "diagnostic", description: "Number of steps used for calibration (no-load steps)", access: "STATE_GET" }),
        local::trvzbt_numeric(#{ name: "closing_steps", attribute: "closingSteps", entity_category: "diagnostic", description: "Number of steps it takes to close the valve", access: "STATE_GET" }),
        local::trvzbt_numeric(#{ name: "valve_opening_limit_voltage", attribute: "valveOpeningLimitVoltage", entity_category: "diagnostic", description: "Valve opening limit voltage", unit: "mV", access: "STATE_GET" }),
        local::trvzbt_numeric(#{ name: "valve_closing_limit_voltage", attribute: "valveClosingLimitVoltage", entity_category: "diagnostic", description: "Valve closing limit voltage", unit: "mV", access: "STATE_GET" }),
        local::trvzbt_numeric(#{ name: "valve_motor_running_voltage", attribute: "valveMotorRunningVoltage", entity_category: "diagnostic", description: "Valve motor running voltage", unit: "mV", access: "STATE_GET" }),
        local::trvzbt_numeric(#{
            name: "heating_valve_position",
            attribute: "valveOpeningDegree",
            entity_category: "config",
            description: "Valve opening percentage during heating.",
            value_min: 0, value_max: 100, value_step: 1, unit: "%",
        }),
        local::trvzbt_numeric(#{
            name: "idle_valve_position",
            attribute: "valveClosingDegree",
            entity_category: "config",
            description: "Valve opening percentage when not heating.Recommended: set the heating valve position higher than the idle valve position.",
            value_min: 0, value_max: 100, value_step: 1, unit: "%",
        }),
        local::trvzbt_numeric(#{
            name: "temperature_accuracy",
            attribute: "temperatureTriggerOfValveOpening",
            entity_category: "config",
            description: "Temperature control accuracy. The range is -0.2 ~ -1°C, with an interval of 0.2, and the default is -1. If the temperature control accuracy is selected as -1°C (default value) and the target temperature is 26 degrees, then TRV-ZBL will close the valve when the room temperature reaches 26 degrees and open the valve at 25 degrees. If -0.4°C is chosen as the temperature control accuracy, then the valve will close when the room temperature reaches 26 degrees and open at 25.6 degrees. ",
            value_min: -1, value_max: -0.2, value_step: 0.2, unit: "°C", scale: 100,
        }),
        local::trvzbt_binary(#{
            name: "smart_temperature_control",
            attribute: "temperatureControlMode",
            entity_category: "config",
            description: "Enable adaptive valve control using a PID algorithm. When enabled, \"Valve Opening Percentage\" and \"Temperature Accuracy\" are unavailable.",
            value_on: ["ON", 0x02],
            value_off: ["OFF", 0x01],
        }),
        sonoff::thermostat_temporary_mode("TRV-ZBT"),
        local::trvzbt_enum(#{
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
        local::trvzbt_numeric(#{
            name: "heat_percentage_hour",
            attribute: "heatPercentageHour",
            entity_category: "diagnostic",
            description: "Heating percentage over the last hour",
            value_min: 0, value_max: 100, value_step: 1, unit: "%",
            access: "STATE_GET",
        }),
        local::trvzbt_enum(#{
            name: "valve_travel_calibration",
            lookup: [["calibrate", 0x01]],
            attribute: "motorTravelCalibration",
            entity_category: "config",
            description: "Calibrates the valve travel range to ensure accurate opening and closing control.",
        }),
        sonoff::motor_travel_calibration_status(),
    ],

    configure: [
        sonoff::read_attributes_in_batches(CLUSTER, [
            0x0000, 0x0010, 0x0021, 0x6000, 0x6002, 0x6003, 0x6004, 0x6005, 0x6006, 0x6007, 0x600b, 0x600c, 0x6011, 0x6013, 0x6014, 0x6016,
            0x601c, 0x601d, 0x601e, 0x6033, 0x6037,
        ]),
    ],
});
