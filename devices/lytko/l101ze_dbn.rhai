// Lytko L101Ze-DBN — Dual channel thermostat with big display
// Port of the zigbee-herdsman-converters definition (src/devices/lytko.ts, "L101Ze-DBN").

device(#{
    zigbee_model: ["L101Ze-DBN"],
    model: "L101Ze-DBN",
    vendor: "Lytko",
    description: "Dual channel thermostat with big display",
    ota: true,
    multi_endpoint: true,

    extend: [
        custom_cluster("hvacThermostat", 513, #{ "occupiedSetback": #{ id: 52, type: 32 }, "lytkoSensor": #{ id: 65280, type: 48, manufacturer_code: 30583 }, "lytkoTargetFirst": #{ id: 65281, type: 16, manufacturer_code: 30583 }, "sensorType": #{ id: 30464, type: 48, manufacturer_code: 30583 }, "targetTempFirst": #{ id: 30465, type: 16, manufacturer_code: 30583 } }),
        custom_cluster("hvacUserInterfaceCfg", 516, #{ "brightnessActive": #{ id: 65280, type: 48, manufacturer_code: 30583 }, "brightnessStandby": #{ id: 65281, type: 48, manufacturer_code: 30583 }, "brightnessActive0": #{ id: 30464, type: 48, manufacturer_code: 30583 }, "brightnessStandby0": #{ id: 30465, type: 48, manufacturer_code: 30583 } }),
        device_endpoints(#{ endpoints: [["1", 1], ["3", 3], ["4", 4]] }),
        thermostat(#{ setpoints: #{ values: #{ "occupiedHeatingSetpoint": #{ "min": 5, "max": 40, "step": 0.5 } }, configure: #{ reporting: #{ "min": "1_SECOND", "max": "2_MINUTES", "change": 50 } } }, system_mode: #{ values: ["off", "heat"], configure: #{ reporting: #{ "min": "1_SECOND", "max": "2_MINUTES", "change": 50 } } }, running_mode: #{ values: ["off", "heat"], configure: #{ reporting: #{ "min": "1_SECOND", "max": "2_MINUTES", "change": 50 } } }, local_temperature_calibration: #{ values: #{ "min": -2.5, "max": 2.5, "step": 0.1 }, configure: #{ reporting: #{ "min": "1_SECOND", "max": "2_MINUTES", "change": 50 } } }, local_temperature: #{ configure: #{ reporting: #{ "min": "1_MINUTE", "max": "2_MINUTES", "change": 50 } } }, endpoint: "3" }),
        thermostat(#{ setpoints: #{ values: #{ "occupiedHeatingSetpoint": #{ "min": 5, "max": 40, "step": 0.5 } }, configure: #{ reporting: #{ "min": "1_SECOND", "max": "2_MINUTES", "change": 50 } } }, system_mode: #{ values: ["off", "heat"], configure: #{ reporting: #{ "min": "1_SECOND", "max": "2_MINUTES", "change": 50 } } }, running_mode: #{ values: ["off", "heat"], configure: #{ reporting: #{ "min": "1_SECOND", "max": "2_MINUTES", "change": 50 } } }, local_temperature_calibration: #{ values: #{ "min": -2.5, "max": 2.5, "step": 0.1 }, configure: #{ reporting: #{ "min": "1_SECOND", "max": "2_MINUTES", "change": 50 } } }, local_temperature: #{ configure: #{ reporting: #{ "min": "1_MINUTE", "max": "2_MINUTES", "change": 50 } } }, endpoint: "4" }),
        identify(),
        binary(#{ name: "child_lock", cluster: "hvacUserInterfaceCfg", attribute: "keypadLockout", description: "Enables/disables physical input on the device", access: "ALL", reporting: #{ min: "1_SECOND", max: "1_HOUR", change: 1 }, value_on: ["lock", 1], value_off: ["unlock", 0], entity_category: "config" }),
        numeric(#{ name: "brigness_Active", label: "Brigness Active", description: "Display brightness in work mode", unit: "%", cluster: "hvacUserInterfaceCfg", attribute: "brightnessActive", value_min: 0, value_max: 100, reporting: #{ min: "1_SECOND", max: "1_HOUR", change: 1 }, access: "ALL", entity_category: "config" }),
        numeric(#{ name: "brigness_Standby", label: "Brigness Standby", description: "Display brightness in standby mode", unit: "%", cluster: "hvacUserInterfaceCfg", attribute: "brightnessStandby", value_min: 0, value_max: 100, reporting: #{ min: "1_SECOND", max: "1_HOUR", change: 1 }, access: "ALL", entity_category: "config" }),
        numeric(#{ name: "occupied_setback", description: "Hysteresis", unit: "°C", cluster: "hvacThermostat", attribute: "occupiedSetback", scale: 10, value_min: 1, value_max: 2.5, value_step: 0.1, precision: 1, reporting: #{ min: "1_SECOND", max: "1_HOUR", change: 1 }, entity_category: "config", endpoint_names: ["3", "4"] }),
        enum_lookup(#{ name: "sensor_type", label: "Sensor", description: "Sensor type", lookup: [["3.3K", 0], ["5.0K", 1], ["6.8K", 2], ["10.0K", 3], ["12.0K", 4], ["14.8K", 5], ["15.0K", 6], ["20.0K", 7], ["33.0K", 8], ["47.0K", 9]], cluster: "hvacThermostat", attribute: "lytkoSensor", reporting: #{ min: "1_SECOND", max: "1_HOUR", change: 1 }, endpoint_name: "3", manufacturer_code: 30583, entity_category: "config" }),
        enum_lookup(#{ name: "sensor_type", label: "Sensor", description: "Sensor type", lookup: [["3.3K", 0], ["5.0K", 1], ["6.8K", 2], ["10.0K", 3], ["12.0K", 4], ["14.8K", 5], ["15.0K", 6], ["20.0K", 7], ["33.0K", 8], ["47.0K", 9]], cluster: "hvacThermostat", attribute: "lytkoSensor", reporting: #{ min: "1_SECOND", max: "1_HOUR", change: 1 }, endpoint_name: "4", manufacturer_code: 30583, entity_category: "config" }),
        enum_lookup(#{ name: "target_first_3", label: "First temperature", description: "Display target/current temperature first", lookup: [["Target", 0], ["Current", 1]], cluster: "hvacThermostat", attribute: "lytkoTargetFirst", reporting: #{ min: "1_SECOND", max: "1_HOUR", change: 1 }, manufacturer_code: 30583, entity_category: "config", endpoint_name: "3" }),
        enum_lookup(#{ name: "target_first_4", label: "First temperature", description: "Display target/current temperature first", lookup: [["Target", 0], ["Current", 1]], cluster: "hvacThermostat", attribute: "lytkoTargetFirst", reporting: #{ min: "1_SECOND", max: "1_HOUR", change: 1 }, manufacturer_code: 30583, entity_category: "config", endpoint_name: "4" }),
    ],
});
