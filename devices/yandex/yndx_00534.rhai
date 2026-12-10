// Yandex YNDX_00534 — Single gang wireless switch
// Port of the zigbee-herdsman-converters definition (src/devices/yandex.ts, "YNDX_00534").

device(#{
    zigbee_model: ["YNDX-00534"],
    model: "YNDX_00534",
    vendor: "Yandex",
    description: "Single gang wireless switch",
    ota: true,

    extend: [
        custom_cluster("manuSpecificYandex", 64515, #{ "switchMode": #{ id: 1, type: 48, manufacturer_code: 5130 }, "switchType": #{ id: 2, type: 48, manufacturer_code: 5130 }, "powerType": #{ id: 3, type: 48, manufacturer_code: 5130 }, "ledIndicator": #{ id: 5, type: 16, manufacturer_code: 5130 }, "interlock": #{ id: 7, type: 16, manufacturer_code: 5130 }, "buttonMode": #{ id: 8, type: 48, manufacturer_code: 5130 }, "displayFlip": #{ id: 9, type: 16, manufacturer_code: 5130 }, "windowDetection": #{ id: 10, type: 16, manufacturer_code: 5130 }, "frostProtection": #{ id: 13, type: 16, manufacturer_code: 5130 }, "scaleProtection": #{ id: 14, type: 16, manufacturer_code: 5130 }, "autoCalibration": #{ id: 15, type: 16, manufacturer_code: 5130 } }, #{ manufacturer_code: 5130, commands: #{ "switchMode": #{ id: 1, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "switchType": #{ id: 2, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "powerType": #{ id: 3, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "ledIndicator": #{ id: 5, parameters: [#{ "name": "value", "type": 16 }] }, "interlock": #{ id: 7, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "buttonMode": #{ id: 8, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "displayFlip": #{ id: 9, parameters: [#{ "name": "value", "type": 16 }] }, "windowDetection": #{ id: 10, parameters: [#{ "name": "value", "type": 16 }] } } }),
        device_endpoints(#{ endpoints: [["down", 1], ["up", 2]] }),
        commands_on_off(#{ endpoint_names: ["up", "down"] }),
        battery(),
    ],
});
