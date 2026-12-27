// Schneider Electric MEG5126-0300/MEG5171-0000 — Merten MEG5171 PlusLink Dimmer insert with Merten Wiser System M Push Button (2fold)
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "MEG5126-0300/MEG5171-0000").

import "local";

device(#{
    zigbee_model: ["2GANG/DIMMER/1"],
    model: "MEG5126-0300/MEG5171-0000",
    vendor: "Schneider Electric",
    description: "Merten MEG5171 PlusLink Dimmer insert with Merten Wiser System M Push Button (2fold)",
    ota: true,
    endpoints: #{ right: 21, left: 22 },
    multi_endpoint: true,

    exposes: [
        e::light().with_brightness().with_level_config(),
        e::numeric("ballast_minimum_level", access::ALL).with_description("Specifies the minimum light output of the ballast").with_value_min(1).with_value_max(254),
        e::numeric("ballast_maximum_level", access::ALL).with_description("Specifies the maximum light output of the ballast").with_value_min(1).with_value_max(254),
        e::enum_("dimmer_mode", access::ALL, ["auto", "rc", "rl", "rl_led"]).with_description("Sets dimming mode to autodetect or fixed RC/RL/RL_LED mode (max load is reduced in RL_LED)"),
    ],

    from_zigbee: [fz::on_off(), fz::brightness(), fz::level_config(), local::fz_wiser_lighting_ballast_configuration()],
    to_zigbee: [tz::light_onoff_brightness(), tz::level_config(), tz::ballast_config(), local::tz_wiser_dimmer_mode()],

    extend: [
        custom_cluster("lightingBallastCfg", 769, #{ "wiserControlMode": #{ id: 57344, type: 48, manufacturer_code: 4190, write: true, max: 255 } }),
        custom_cluster("manuSpecificSchneiderLightSwitchConfiguration", 65303, #{ "ledIndication": #{ id: 0, type: 48, write: true, max: 255 }, "upSceneID": #{ id: 16, type: 32, write: true, max: 255 }, "upGroupID": #{ id: 17, type: 33, write: true, max: 65535 }, "downSceneID": #{ id: 32, type: 32, write: true, max: 255 }, "downGroupID": #{ id: 33, type: 33, write: true, max: 65535 }, "switchActions": #{ id: 1, type: 48, write: true, max: 255 } }, #{ manufacturer_code: 4190 }),
        enum_lookup(#{ name: "indicator_mode", lookup: [["reverse_with_load", 2], ["consistent_with_load", 0], ["always_off", 3], ["always_on", 1], ["flash_on_click", 4]], cluster: "manuSpecificSchneiderLightSwitchConfiguration", attribute: "ledIndication", description: "Set Indicator Mode for right switch.", endpoint_name: "right" }),
        enum_lookup(#{ name: "indicator_mode", lookup: [["reverse_with_load", 2], ["consistent_with_load", 0], ["always_off", 3], ["always_on", 1], ["flash_on_click", 4]], cluster: "manuSpecificSchneiderLightSwitchConfiguration", attribute: "ledIndication", description: "Set Indicator Mode for left switch.", endpoint_name: "left" }),
        enum_lookup(#{ name: "switch_actions", lookup: [["light", 0], ["light_opposite", 254], ["dimmer", 1], ["dimmer_opposite", 253], ["standard_shutter", 2], ["standard_shutter_opposite", 252], ["schneider_shutter", 3], ["schneider_shutter_opposite", 251], ["scene", 4], ["toggle_light", 5], ["toggle_dimmer", 6], ["alternate_light", 7], ["alternate_dimmer", 8], ["not_used", 127]], cluster: "manuSpecificSchneiderLightSwitchConfiguration", attribute: "switchActions", description: "Set Switch Action for right Button.", endpoint_name: "right" }),
        enum_lookup(#{ name: "switch_actions", lookup: [["light", 0], ["light_opposite", 254], ["dimmer", 1], ["dimmer_opposite", 253], ["standard_shutter", 2], ["standard_shutter_opposite", 252], ["schneider_shutter", 3], ["schneider_shutter_opposite", 251], ["scene", 4], ["toggle_light", 5], ["toggle_dimmer", 6], ["alternate_light", 7], ["alternate_dimmer", 8], ["not_used", 127]], cluster: "manuSpecificSchneiderLightSwitchConfiguration", attribute: "switchActions", description: "Set Switch Action for left Button.", endpoint_name: "left" }),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 3 }),
        zcl::bind("lightingBallastCfg", #{ endpoint: 3 }),
        reporting::on_off(#{ endpoint: 3 }),
        reporting::brightness(#{ endpoint: 3 }),
    ],
});
