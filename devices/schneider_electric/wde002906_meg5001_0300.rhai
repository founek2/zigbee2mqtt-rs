// Schneider Electric WDE002906/MEG5001-0300 — Wiser wireless switch 1-gang or 2-gang
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "WDE002906/MEG5001-0300").

device(#{
    zigbee_model: ["FLS/SYSTEM-M/4"],
    model: "WDE002906/MEG5001-0300",
    vendor: "Schneider Electric",
    description: "Wiser wireless switch 1-gang or 2-gang",
    ota: true,

    extend: [
        battery(),
        device_endpoints(#{ endpoints: [["right", 21], ["left", 22]] }),
        custom_cluster("manuSpecificSchneiderLightSwitchConfiguration", 65303, #{ "ledIndication": #{ id: 0, type: 48, manufacturer_code: 4190 }, "upSceneID": #{ id: 16, type: 32, manufacturer_code: 4190 }, "upGroupID": #{ id: 17, type: 33, manufacturer_code: 4190 }, "downSceneID": #{ id: 32, type: 32, manufacturer_code: 4190 }, "downGroupID": #{ id: 33, type: 33, manufacturer_code: 4190 }, "switchActions": #{ id: 1, type: 48, manufacturer_code: 4190 } }, #{ manufacturer_code: 4190 }),
        enum_lookup(#{ name: "switch_actions", lookup: [["light", 0], ["light_opposite", 254], ["dimmer", 1], ["dimmer_opposite", 253], ["standard_shutter", 2], ["standard_shutter_opposite", 252], ["schneider_shutter", 3], ["schneider_shutter_opposite", 251], ["scene", 4], ["toggle_light", 5], ["toggle_dimmer", 6], ["alternate_light", 7], ["alternate_dimmer", 8], ["not_used", 127]], cluster: "manuSpecificSchneiderLightSwitchConfiguration", attribute: "switchActions", description: "Set Switch Action for right Button.", endpoint_name: "right" }),
        enum_lookup(#{ name: "switch_actions", lookup: [["light", 0], ["light_opposite", 254], ["dimmer", 1], ["dimmer_opposite", 253], ["standard_shutter", 2], ["standard_shutter_opposite", 252], ["schneider_shutter", 3], ["schneider_shutter_opposite", 251], ["scene", 4], ["toggle_light", 5], ["toggle_dimmer", 6], ["alternate_light", 7], ["alternate_dimmer", 8], ["not_used", 127]], cluster: "manuSpecificSchneiderLightSwitchConfiguration", attribute: "switchActions", description: "Set Switch Action for left Button.", endpoint_name: "left" }),
        commands_on_off(#{ endpoint_names: ["right", "left"] }),
        commands_level_ctrl(#{ endpoint_names: ["right", "left"] }),
    ],
});
