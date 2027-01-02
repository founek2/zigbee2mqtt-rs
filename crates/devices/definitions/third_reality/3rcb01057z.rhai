// Third Reality 3RCB01057Z — Smart Color Bulb ZL1
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3RCB01057Z").

device(#{
    // "3RCB1106Z": from ZHA (zhaquirks/thirdreality/color_light.py, zha-quirks 2.6.0), not in zigbee2mqtt.
    zigbee_model: ["3RCB01057Z", "3RCB02070Z", "3RCB1095Z", "3RCB1097Z", "3RCB1106Z"],
    model: "3RCB01057Z",
    vendor: "Third Reality",
    description: "Smart Color Bulb ZL1",
    white_label: [
        #{ vendor: "Third Reality", model: "3RCB02070Z", description: "Smart Color Bulb ZL4", fingerprint: [#{ model_id: "3RCB02070Z" }] },
        #{ vendor: "Third Reality", model: "3RCB1095Z", description: "Smart Color Bulb ZL2", fingerprint: [#{ model_id: "3RCB1095Z" }] },
        #{ vendor: "Third Reality", model: "3RCB1097Z", description: "Smart Color Bulb LZ12", fingerprint: [#{ model_id: "3RCB1097Z" }] },
    ],
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [142, 454] }, color: #{ modes: ["xy", "hs"], enhanced_hue: false } }),
        custom_cluster("3rColorLightSpecialCluster", 65284, #{ "allowBind": #{ id: 32, type: 32, write: true, max: 1 } }, #{ manufacturer_code: 5127 }),
        enum_lookup(#{ name: "start_bind", lookup: [["StartBind", 1]], cluster: "3rColorLightSpecialCluster", attribute: "allowBind", description: "Start bind the light to the controller", access: "ALL" }),
    ],
});
