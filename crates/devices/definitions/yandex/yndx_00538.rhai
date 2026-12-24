// Yandex YNDX_00538 — Double relay
// Port of the zigbee-herdsman-converters definition (src/devices/yandex.ts, "YNDX_00538").

import "local";

device(#{
    zigbee_model: ["YNDX-00538"],
    model: "YNDX_00538",
    vendor: "Yandex",
    description: "Double relay",
    ota: true,

    extend: [
        local::reinterview("YNDX_00538"),
        custom_cluster("manuSpecificYandex", 64515, #{ "switchMode": #{ id: 1, type: 48, write: true, max: 255 }, "switchType": #{ id: 2, type: 48, write: true, max: 255 }, "powerType": #{ id: 3, type: 48, write: true, max: 255 }, "ledIndicator": #{ id: 5, type: 16, write: true }, "interlock": #{ id: 7, type: 16, write: true }, "buttonMode": #{ id: 8, type: 48, write: true, max: 255 }, "displayFlip": #{ id: 9, type: 16, write: true }, "windowDetection": #{ id: 10, type: 16, write: true }, "frostProtection": #{ id: 13, type: 16, write: true }, "scaleProtection": #{ id: 14, type: 16, write: true }, "autoCalibration": #{ id: 15, type: 16, write: true } }, #{ manufacturer_code: 5130, commands: #{ "switchMode": #{ id: 1, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "switchType": #{ id: 2, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "powerType": #{ id: 3, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "ledIndicator": #{ id: 5, parameters: [#{ "name": "value", "type": 16 }] }, "interlock": #{ id: 7, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "buttonMode": #{ id: 8, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "displayFlip": #{ id: 9, parameters: [#{ "name": "value", "type": 16 }] }, "windowDetection": #{ id: 10, parameters: [#{ "name": "value", "type": 16 }] } } }),
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["b1", 3], ["b2", 4]] }),
        on_off(#{ endpoint_names: ["1", "2"] }),
        local::enum_lookup_with_set_command(#{ name: "power_type", cluster: "manuSpecificYandex", attribute: "powerType", set_command: 0x03, manufacturer_code: 5130, description: "Power supply type", lookup: [["low", 2], ["medium", 1], ["high", 0]], entity_category: "config" }),
        local::binary_with_set_command(#{ name: "interlock", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "manuSpecificYandex", attribute: "interlock", set_command: 0x07, manufacturer_code: 5130, description: "Interlock", entity_category: "config" }),
        local::enum_lookup_with_set_command(#{ name: "switch_type", cluster: "manuSpecificYandex", attribute: "switchType", set_command: 0x02, manufacturer_code: 5130, description: "External switch type 1", lookup: [["rocker", 0], ["button", 1], ["decoupled", 2]], entity_category: "config", endpoint_name: "1" }),
        local::enum_lookup_with_set_command(#{ name: "switch_type", cluster: "manuSpecificYandex", attribute: "switchType", set_command: 0x02, manufacturer_code: 5130, description: "External switch type 2", lookup: [["rocker", 0], ["button", 1], ["decoupled", 2]], entity_category: "config", endpoint_name: "2" }),
        commands_on_off(#{ endpoint_names: ["b1", "b2"] }),
    ],
});
