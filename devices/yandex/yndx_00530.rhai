// Yandex YNDX_00530 — Dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/yandex.ts, "YNDX_00530").

import "local";

device(#{
    zigbee_model: ["YNDX-00530"],
    model: "YNDX_00530",
    vendor: "Yandex",
    description: "Dimmer",
    ota: true,

    extend: [
        custom_cluster("manuSpecificYandex", 64515, #{ "switchMode": #{ id: 1, type: 48 }, "switchType": #{ id: 2, type: 48 }, "powerType": #{ id: 3, type: 48 }, "ledIndicator": #{ id: 5, type: 16 }, "interlock": #{ id: 7, type: 16 }, "buttonMode": #{ id: 8, type: 48 }, "displayFlip": #{ id: 9, type: 16 }, "windowDetection": #{ id: 10, type: 16 }, "frostProtection": #{ id: 13, type: 16 }, "scaleProtection": #{ id: 14, type: 16 }, "autoCalibration": #{ id: 15, type: 16 } }, #{ manufacturer_code: 5130, commands: #{ "switchMode": #{ id: 1, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "switchType": #{ id: 2, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "powerType": #{ id: 3, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "ledIndicator": #{ id: 5, parameters: [#{ "name": "value", "type": 16 }] }, "interlock": #{ id: 7, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "buttonMode": #{ id: 8, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "displayFlip": #{ id: 9, parameters: [#{ "name": "value", "type": 16 }] }, "windowDetection": #{ id: 10, parameters: [#{ "name": "value", "type": 16 }] } } }),
        light(#{ effect: true, power_on_behavior: true, configure_reporting: true, level_reporting_config: #{ min: "MIN", max: "MAX", change: 1 } }),
        lighting_ballast(),
        local::binary_with_set_command(#{ name: "led_indicator", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "manuSpecificYandex", attribute: "ledIndicator", set_command: 0x05, manufacturer_code: 5130, description: "Led indicator", entity_category: "config" }),
        local::enum_lookup_with_set_command(#{ name: "button_mode", cluster: "manuSpecificYandex", attribute: "buttonMode", set_command: 0x08, manufacturer_code: 5130, description: "Dimmer button mode", lookup: [["general", 0], ["alternative", 1]], entity_category: "config" }),
    ],
});
