// Schneider Electric WDE002960 — Push button dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "WDE002960").

import "local";

device(#{
    zigbee_model: ["NHPB/UNIDIM/1"],
    model: "WDE002960",
    vendor: "Schneider Electric",
    description: "Push button dimmer",
    ota: true,

    exposes: [
        e::light().with_brightness().with_level_config(),
        e::numeric("ballast_minimum_level", access::ALL).with_description("Specifies the minimum light output of the ballast").with_value_min(1).with_value_max(254),
        e::numeric("ballast_maximum_level", access::ALL).with_description("Specifies the maximum light output of the ballast").with_value_min(1).with_value_max(254),
        e::enum_("dimmer_mode", access::ALL, ["auto", "rc", "rl", "rl_led"]).with_description("Sets dimming mode to autodetect or fixed RC/RL/RL_LED mode (max load is reduced in RL_LED)"),
    ],

    from_zigbee: [fz::on_off(), fz::brightness(), fz::level_config(), local::fz_wiser_lighting_ballast_configuration()],
    to_zigbee: [tz::light_onoff_brightness(), tz::level_config(), tz::ballast_config(), local::tz_wiser_dimmer_mode()],

    extend: [
        custom_cluster("lightingBallastCfg", 769, #{ "wiserControlMode": #{ id: 57344, type: 48, manufacturer_code: 4190 } }),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 3 }),
        zcl::bind("lightingBallastCfg", #{ endpoint: 3 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 3 }),
        zcl::report("genLevelCtrl", "currentLevel", 1, 3600, 1, #{ endpoint: 3 }),
    ],
});
