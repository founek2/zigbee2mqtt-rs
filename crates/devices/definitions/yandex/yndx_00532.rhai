// Yandex YNDX_00532 — Double gang switch
// Port of the zigbee-herdsman-converters definition (src/devices/yandex.ts, "YNDX_00532").

import "local";

device(#{
    zigbee_model: ["YNDX-00532"],
    model: "YNDX_00532",
    vendor: "Yandex",
    description: "Double gang switch",
    ota: true,

    extend: [
        local::reinterview("YNDX_00532"),
        custom_cluster("manuSpecificYandex", 64515, #{ "switchMode": #{ id: 1, type: 48, write: true, max: 255 }, "switchType": #{ id: 2, type: 48, write: true, max: 255 }, "powerType": #{ id: 3, type: 48, write: true, max: 255 }, "ledIndicator": #{ id: 5, type: 16, write: true }, "interlock": #{ id: 7, type: 16, write: true }, "buttonMode": #{ id: 8, type: 48, write: true, max: 255 }, "displayFlip": #{ id: 9, type: 16, write: true }, "windowDetection": #{ id: 10, type: 16, write: true }, "frostProtection": #{ id: 13, type: 16, write: true }, "scaleProtection": #{ id: 14, type: 16, write: true }, "autoCalibration": #{ id: 15, type: 16, write: true } }, #{ manufacturer_code: 5130, commands: #{ "switchMode": #{ id: 1, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "switchType": #{ id: 2, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "powerType": #{ id: 3, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "ledIndicator": #{ id: 5, parameters: [#{ "name": "value", "type": 16 }] }, "interlock": #{ id: 7, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "buttonMode": #{ id: 8, parameters: [#{ "name": "value", "type": 32, "max": 255 }] }, "displayFlip": #{ id: 9, parameters: [#{ "name": "value", "type": 16 }] }, "windowDetection": #{ id: 10, parameters: [#{ "name": "value", "type": 16 }] } } }),
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["b1_down", 3], ["b2_down", 4], ["b1_up", 5], ["b2_up", 6]] }),
        on_off(#{ endpoint_names: ["1", "2"] }),
        local::enum_lookup_with_set_command(#{ name: "power_type", cluster: "manuSpecificYandex", attribute: "powerType", set_command: 0x03, manufacturer_code: 5130, description: "Power supply type", lookup: [["full", 3], ["low", 2], ["medium", 1], ["high", 0]], entity_category: "config" }),
        commands_on_off(#{ endpoint_names: ["b1_up", "b1_down", "b2_up", "b2_down"] }),
        local::enum_lookup_with_set_command(#{ name: "operation_mode", cluster: "manuSpecificYandex", attribute: "switchMode", set_command: 0x01, manufacturer_code: 5130, description: "Switch mode (control_relay - the button control the relay, decoupled - button send events when pressed)", lookup: [["control_relay", 0], ["up_decoupled", 1], ["decoupled", 2], ["down_decoupled", 3]], entity_category: "config", endpoint_name: "1" }),
        local::enum_lookup_with_set_command(#{ name: "operation_mode", cluster: "manuSpecificYandex", attribute: "switchMode", set_command: 0x01, manufacturer_code: 5130, description: "Switch mode (control_relay - the buttons control the relay, decoupled - buttons send events when pressed)", lookup: [["control_relay", 0], ["up_decoupled", 1], ["decoupled", 2], ["down_decoupled", 3]], entity_category: "config", endpoint_name: "2" }),
        binary(#{ name: "led_indicator", cluster: "manuSpecificYandex", attribute: "ledIndicator", value_on: ["ON", 1], value_off: ["OFF", 0], manufacturer_code: 5130, description: "Led indicator", entity_category: "config" }),
    ],
});
