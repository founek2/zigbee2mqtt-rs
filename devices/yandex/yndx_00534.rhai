// Yandex YNDX_00534 — Single gang wireless switch
// Port of the zigbee-herdsman-converters definition (src/devices/yandex.ts, "YNDX_00534").
// The commands of the custom cluster manuSpecificYandex (switchMode, switchType, powerType, ledIndicator, interlock, buttonMode, displayFlip, windowDetection) are left out: nothing in the definition uses them.

device(#{
    zigbee_model: ["YNDX-00534"],
    model: "YNDX_00534",
    vendor: "Yandex",
    description: "Single gang wireless switch",
    ota: true,

    extend: [
        custom_cluster("manuSpecificYandex", 64515, #{ "switchMode": #{ id: 1, type: 48, manufacturer_code: 5130 }, "switchType": #{ id: 2, type: 48, manufacturer_code: 5130 }, "powerType": #{ id: 3, type: 48, manufacturer_code: 5130 }, "ledIndicator": #{ id: 5, type: 16, manufacturer_code: 5130 }, "interlock": #{ id: 7, type: 16, manufacturer_code: 5130 }, "buttonMode": #{ id: 8, type: 48, manufacturer_code: 5130 }, "displayFlip": #{ id: 9, type: 16, manufacturer_code: 5130 }, "windowDetection": #{ id: 10, type: 16, manufacturer_code: 5130 }, "frostProtection": #{ id: 13, type: 16, manufacturer_code: 5130 }, "scaleProtection": #{ id: 14, type: 16, manufacturer_code: 5130 }, "autoCalibration": #{ id: 15, type: 16, manufacturer_code: 5130 } }, #{ manufacturer_code: 5130 }),
        device_endpoints(#{ endpoints: [["down", 1], ["up", 2]] }),
        commands_on_off(#{ endpoint_names: ["up", "down"] }),
        battery(),
    ],
});
