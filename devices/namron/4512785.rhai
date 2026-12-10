// Namron 4512785 — Zigbee 30A relay with NTC temperature sensors and water leak detection
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4512785").

device(#{
    zigbee_model: ["4512785"],
    model: "4512785",
    vendor: "Namron",
    description: "Zigbee 30A relay with NTC temperature sensors and water leak detection",

    extend: [
        custom_cluster("namronPrivate04E0", 1248, #{ "ntc2Temperature": #{ id: 0, type: 41 }, "ntcSensorType1": #{ id: 1, type: 48 }, "ntcSensorType2": #{ id: 2, type: 48 }, "waterSensorValue": #{ id: 3, type: 16 }, "ntcCalibration1": #{ id: 4, type: 40 }, "ntcCalibration2": #{ id: 5, type: 40 }, "waterAlarmRelayAction": #{ id: 6, type: 48 }, "ntc1OperationSelect": #{ id: 7, type: 48 }, "ntc2OperationSelect": #{ id: 8, type: 48 }, "ntc1RelayAutoTemp": #{ id: 9, type: 41 }, "ntc2RelayAutoTemp": #{ id: 10, type: 41 }, "overrideOption": #{ id: 11, type: 48 }, "ntc1TempHysteresis": #{ id: 12, type: 40 }, "ntc2TempHysteresis": #{ id: 13, type: 40 }, "waterConditionAlarm": #{ id: 14, type: 16 }, "ntcConditionAlarm": #{ id: 15, type: 16 }, "isExecuteCondition": #{ id: 16, type: 16 } }),
        on_off(#{ power_on_behavior: true }),
        electricity_meter(#{ voltage: #{ divisor: 10 }, current: #{ divisor: 1000 }, power: #{ divisor: 1 }, energy: #{ divisor: 100 } }),
        custom_cluster("genDeviceTempCfg", 2, #{ "currentTemperature": #{ id: 0, type: 41 } }),
        without_from_zigbee(numeric(#{ name: "device_temperature", cluster: "genDeviceTempCfg", attribute: "currentTemperature", reporting: #{ min: 15, max: 600, change: 10 }, description: "Internal device temperature", unit: "°C", access: "STATE_GET", entity_category: "diagnostic" })),
        extend(#{ from_zigbee: [#{ cluster: "genDeviceTempCfg", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
                if "currentTemperature" in msg.data {
                    let raw = msg.data.currentTemperature;
                    if raw != -32768 && raw != 0x8000 {
                        return #{ device_temperature: precision_round(raw, 2) / 10.0 };
                    }
                }
                ()
            } }] }),
        without_from_zigbee(numeric(#{ name: "ntc1_temperature", cluster: "msTemperatureMeasurement", attribute: "measuredValue", reporting: #{ min: 15, max: 600, change: 10 }, description: "External NTC1 temperature probe", unit: "°C", access: "STATE_GET" })),
        extend(#{ from_zigbee: [#{ cluster: "msTemperatureMeasurement", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
                if "measuredValue" in msg.data {
                    let raw = msg.data.measuredValue;
                    if raw != -32768 && raw != 0x8000 {
                        return #{ ntc1_temperature: precision_round(raw, 2) / 100.0 };
                    }
                }
                ()
            } }] }),
        without_from_zigbee(numeric(#{ name: "ntc2_temperature", cluster: "namronPrivate04E0", attribute: "ntc2Temperature", reporting: #{ min: 15, max: 600, change: 10 }, description: "External NTC2 temperature probe", unit: "°C", access: "STATE_GET" })),
        extend(#{ from_zigbee: [#{ cluster: "namronPrivate04E0", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
                if "ntc2Temperature" in msg.data {
                    let raw = msg.data.ntc2Temperature;
                    if raw != -32768 && raw != 0x8000 {
                        return #{ ntc2_temperature: precision_round(raw, 2) / 100.0 };
                    }
                }
                ()
            } }] }),
        binary(#{ name: "water_sensor", cluster: "namronPrivate04E0", attribute: "waterSensorValue", description: "External water sensor (true = water detected)", value_on: [true, 1], value_off: [false, 0], access: "STATE_GET", reporting: #{ min: 1, max: 300, change: 1 } }),
        enum_lookup(#{ name: "ntc1_sensor_type", lookup: [["none", 0], ["NTC-10K", 1], ["NTC-12K", 2], ["NTC-15K", 3], ["NTC-22K", 4], ["NTC-33K", 5], ["NTC-47K", 6]], cluster: "namronPrivate04E0", attribute: "ntcSensorType1", description: "NTC probe type for sensor #1 (must be set for temperature reporting)", entity_category: "config" }),
        enum_lookup(#{ name: "ntc2_sensor_type", lookup: [["none", 0], ["NTC-10K", 1], ["NTC-12K", 2], ["NTC-15K", 3], ["NTC-22K", 4], ["NTC-33K", 5], ["NTC-47K", 6]], cluster: "namronPrivate04E0", attribute: "ntcSensorType2", description: "NTC probe type for sensor #2 (must be set for temperature reporting)", entity_category: "config" }),
        enum_lookup(#{ name: "water_alarm_relay_action", lookup: [["no_action", 0], ["turn_off_restore", 1], ["turn_on_restore", 2], ["turn_off_stay", 3], ["turn_on_stay", 4], ["no_water_turn_off", 5], ["no_water_turn_on", 6]], cluster: "namronPrivate04E0", attribute: "waterAlarmRelayAction", description: "Relay behavior when water sensor detects a leak", entity_category: "config" }),
        enum_lookup(#{ name: "ntc1_operation_mode", lookup: [["no_action", 0], ["off_when_hot_on_when_cold", 1], ["on_when_hot_off_when_cold", 2], ["off_when_hot_stay", 3], ["on_when_hot_stay", 4]], cluster: "namronPrivate04E0", attribute: "ntc1OperationSelect", description: "Relay behavior based on NTC1 temperature threshold", entity_category: "config" }),
        enum_lookup(#{ name: "ntc2_operation_mode", lookup: [["no_action", 0], ["off_when_hot_on_when_cold", 1], ["on_when_hot_off_when_cold", 2], ["off_when_hot_stay", 3], ["on_when_hot_stay", 4]], cluster: "namronPrivate04E0", attribute: "ntc2OperationSelect", description: "Relay behavior based on NTC2 temperature threshold", entity_category: "config" }),
        numeric(#{ name: "ntc1_relay_auto_temp", cluster: "namronPrivate04E0", attribute: "ntc1RelayAutoTemp", description: "Temperature threshold for NTC1 relay control", unit: "°C", value_min: 0, value_max: 100, value_step: 0.1, scale: 10, precision: 1, entity_category: "config" }),
        numeric(#{ name: "ntc2_relay_auto_temp", cluster: "namronPrivate04E0", attribute: "ntc2RelayAutoTemp", description: "Temperature threshold for NTC2 relay control", unit: "°C", value_min: 0, value_max: 100, value_step: 0.1, scale: 10, precision: 1, entity_category: "config" }),
        enum_lookup(#{ name: "override_option", lookup: [["no_priority", 0], ["water_alarm_priority", 1], ["ntc_priority", 2]], cluster: "namronPrivate04E0", attribute: "overrideOption", description: "Priority when both water alarm and temperature conditions trigger", entity_category: "config" }),
        numeric(#{ name: "ntc1_calibration", cluster: "namronPrivate04E0", attribute: "ntcCalibration1", description: "Temperature calibration offset for NTC1", unit: "°C", value_min: -10, value_max: 10, entity_category: "config" }),
        numeric(#{ name: "ntc2_calibration", cluster: "namronPrivate04E0", attribute: "ntcCalibration2", description: "Temperature calibration offset for NTC2", unit: "°C", value_min: -10, value_max: 10, entity_category: "config" }),
        numeric(#{ name: "ntc1_temp_hysteresis", cluster: "namronPrivate04E0", attribute: "ntc1TempHysteresis", description: "Temperature hysteresis for NTC1 relay control", unit: "°C", value_min: -10, value_max: 10, entity_category: "config" }),
        numeric(#{ name: "ntc2_temp_hysteresis", cluster: "namronPrivate04E0", attribute: "ntc2TempHysteresis", description: "Temperature hysteresis for NTC2 relay control", unit: "°C", value_min: -10, value_max: 10, entity_category: "config" }),
        binary(#{ name: "water_condition_alarm", cluster: "namronPrivate04E0", attribute: "waterConditionAlarm", description: "Water leak alarm active", value_on: [true, 1], value_off: [false, 0], access: "STATE" }),
        binary(#{ name: "ntc_condition_alarm", cluster: "namronPrivate04E0", attribute: "ntcConditionAlarm", description: "NTC temperature alarm active", value_on: [true, 1], value_off: [false, 0], access: "STATE" }),
        binary(#{ name: "is_execute_condition", cluster: "namronPrivate04E0", attribute: "isExecuteCondition", description: "Relay action triggered by conditions", value_on: [true, 1], value_off: [false, 0], access: "STATE" }),
        extend(#{
            options: [e::numeric("temperature_poll_interval", access::SET).with_description("Polling interval for NTC temperature sensors (default: 300s, -1 to disable)").with_value_min(-1)],
            poll: #{ interval: 300, option: "temperature_poll_interval", actions: [
                zcl::read("genOnOff", ["onOff"], #{ endpoint: 1 }),
                zcl::read("msTemperatureMeasurement", ["measuredValue"], #{ endpoint: 1 }),
                zcl::read("namronPrivate04E0", ["ntc2Temperature", "waterSensorValue", "waterConditionAlarm", "ntcConditionAlarm", "isExecuteCondition"], #{ endpoint: 1 }),
            ] },
        }),
    ],
});
