// Yandex YNDX-00518 — Thermostatic radiator valve
// Port of the zigbee-herdsman-converters definition (src/devices/yandex.ts, "YNDX-00518").

import "local";

device(#{
    zigbee_model: ["YNDX-00518"],
    model: "YNDX-00518",
    vendor: "Yandex",
    description: "Thermostatic radiator valve",
    ota: true,

    extend: [
        custom_cluster("manuSpecificYandex", 64515, #{ "switchMode": #{ id: 1, type: 48 }, "switchType": #{ id: 2, type: 48 }, "powerType": #{ id: 3, type: 48 }, "ledIndicator": #{ id: 5, type: 16 }, "interlock": #{ id: 7, type: 16 }, "buttonMode": #{ id: 8, type: 48 }, "displayFlip": #{ id: 9, type: 16 }, "windowDetection": #{ id: 10, type: 16 }, "frostProtection": #{ id: 13, type: 16 }, "scaleProtection": #{ id: 14, type: 16 }, "autoCalibration": #{ id: 15, type: 16 } }, #{ manufacturer_code: 4911, commands: #{ "switchMode": #{ id: 1, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "switchType": #{ id: 2, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "powerType": #{ id: 3, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "ledIndicator": #{ id: 5, parameters: [#{ "name": "value", "type": 16 }] }, "interlock": #{ id: 7, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "buttonMode": #{ id: 8, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "displayFlip": #{ id: 9, parameters: [#{ "name": "value", "type": 16 }] }, "windowDetection": #{ id: 10, parameters: [#{ "name": "value", "type": 16 }] } } }),
        custom_cluster("hvacThermostat", 513, #{ "calibrated": #{ id: 61440, type: 16, manufacturer_code: 4911 } }, #{ commands: #{ "calibrate": #{ id: 0, parameters: [#{ "name": "value", "type": 32, "max": 255 }] } } }),
        on_off(#{ power_on_behavior: false }),
        thermostat(#{ local_temperature: #{ configure: #{ reporting: #{ "min": "1_MINUTE", "max": "2_MINUTES", "change": 50 } } }, setpoints: #{ values: #{ "occupiedHeatingSetpoint": #{ "min": 5, "max": 30, "step": 0.5 } }, configure: #{ reporting: #{ "min": "1_SECOND", "max": "2_MINUTES", "change": 50 } } }, local_temperature_calibration: #{ values: true } }),
        local::binary_with_set_command(#{ name: "display_flip", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "manuSpecificYandex", attribute: "displayFlip", set_command: 0x09, manufacturer_code: 4911, description: "Flip display orientation", entity_category: "config" }),
        binary(#{ name: "child_lock", value_on: ["LOCK", 1], value_off: ["UNLOCK", 0], cluster: "hvacUserInterfaceCfg", attribute: "keypadLockout", description: "Enables/disables physical input on the device", access: "ALL", reporting: #{ min: 0, max: 3600, change: 0 } }),
        binary(#{ name: "frost_protection", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "manuSpecificYandex", attribute: "frostProtection", description: "Enables/disables antifreeze function", access: "ALL", manufacturer_code: 4911 }),
        local::binary_with_set_command(#{ name: "window_detection", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "manuSpecificYandex", attribute: "windowDetection", set_command: 0x0a, manufacturer_code: 4911, description: "Enables/disables window detection on the device", access: "ALL" }),
        binary(#{ name: "scale_protection", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "manuSpecificYandex", attribute: "scaleProtection", description: "Enables/disables anti-scale protection", access: "ALL", manufacturer_code: 4911 }),
        binary(#{ name: "auto_calibration", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "manuSpecificYandex", attribute: "autoCalibration", description: "Enables/disables auto calibration", access: "ALL", manufacturer_code: 4911 }),
        local::binary_with_set_command(#{ name: "calibrated", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "hvacThermostat", attribute: "calibrated", set_command: 0x00, manufacturer_code: 4911, description: "OFF if calibration needs to be performed", entity_category: "config", reporting: #{ min: 0, max: 3600, change: 0 } }),
        battery(#{ voltage: true }),
    ],
});
