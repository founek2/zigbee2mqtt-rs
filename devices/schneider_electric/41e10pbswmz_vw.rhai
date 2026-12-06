// Schneider Electric 41E10PBSWMZ-VW — Wiser 40/300-Series module switch 10AX with ControlLink
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "41E10PBSWMZ-VW").

device(#{
    zigbee_model: ["CH10AX/SWITCH/1"],
    model: "41E10PBSWMZ-VW",
    vendor: "Schneider Electric",
    description: "Wiser 40/300-Series module switch 10AX with ControlLink",
    ota: true,
    endpoints: #{ smart: 21 },
    multi_endpoint: true,

    extend: [
        custom_cluster("manuSpecificSchneiderLightSwitchConfiguration", 65303, #{ "ledIndication": #{ id: 0, type: 48, manufacturer_code: 4190 }, "upSceneID": #{ id: 16, type: 32, manufacturer_code: 4190 }, "upGroupID": #{ id: 17, type: 33, manufacturer_code: 4190 }, "downSceneID": #{ id: 32, type: 32, manufacturer_code: 4190 }, "downGroupID": #{ id: 33, type: 33, manufacturer_code: 4190 }, "switchActions": #{ id: 1, type: 48, manufacturer_code: 4190 } }, #{ manufacturer_code: 4190 }),
        on_off(#{ power_on_behavior: false }),
        enum_lookup(#{ name: "indicator_mode", lookup: [["reverse_with_load", 2], ["consistent_with_load", 0], ["always_off", 3], ["always_on", 1], ["flash_on_click", 4]], cluster: "manuSpecificSchneiderLightSwitchConfiguration", attribute: "ledIndication", description: "Set Indicator Mode for smart switch.", endpoint_name: "smart" }),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
    ],
});
