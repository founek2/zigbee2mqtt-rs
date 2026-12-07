// Schneider Electric WDE002386 — Push button dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "WDE002386").

import "local";

device(#{
    zigbee_model: ["NHPB/DIMMER/1"],
    model: "WDE002386",
    vendor: "Schneider Electric",
    description: "Push button dimmer",
    omit_optional_level_and_color_params: true,
    ota: true,

    extend: [
        custom_cluster("manuSpecificSchneiderLightSwitchConfiguration", 65303, #{ "ledIndication": #{ id: 0, type: 48 }, "upSceneID": #{ id: 16, type: 32 }, "upGroupID": #{ id: 17, type: 33 }, "downSceneID": #{ id: 32, type: 32 }, "downGroupID": #{ id: 33, type: 33 }, "switchActions": #{ id: 1, type: 48 } }, #{ manufacturer_code: 4190 }),
        light(#{ effect: false, power_on_behavior: true, configure_reporting: true, level_config: #{ features: ["on_level", "current_level_startup"] } }),
        lighting_ballast(),
        identify(),
        custom_cluster("lightingBallastCfg", 769, #{ "wiserControlMode": #{ id: 57344, type: 48, manufacturer_code: 4190 } }),
        local::dimming_mode(),
        enum_lookup(#{ name: "indicator_mode", lookup: [["reverse_with_load", 2], ["consistent_with_load", 0], ["always_off", 3], ["always_on", 1], ["flash_on_click", 4]], cluster: "manuSpecificSchneiderLightSwitchConfiguration", attribute: "ledIndication", description: "Set Indicator Mode." }),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 3 }),
        zcl::bind("lightingBallastCfg", #{ endpoint: 3 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 3 }),
        zcl::report("genLevelCtrl", "currentLevel", 1, 3600, 1, #{ endpoint: 3 }),
    ],
});
