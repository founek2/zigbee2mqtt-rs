// Schneider Electric CCT5010-0001 — Micro module dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "CCT5010-0001").

import "local";

device(#{
    zigbee_model: ["PUCK/DIMMER/1"],
    model: "CCT5010-0001",
    vendor: "Schneider Electric",
    description: "Micro module dimmer",
    white_label: [
        #{ vendor: "ELKO", model: "EKO07090" },
        #{ vendor: "Schneider Electric", model: "550B1012" },
    ],
    ota: true,

    exposes: [
        e::numeric("ballast_minimum_level", access::ALL).with_description("Specifies the minimum light output of the ballast").with_value_min(1).with_value_max(254),
        e::numeric("ballast_maximum_level", access::ALL).with_description("Specifies the maximum light output of the ballast").with_value_min(1).with_value_max(254),
        e::enum_("dimmer_mode", access::ALL, ["auto", "rc", "rl", "rl_led"]).with_description("Sets dimming mode to autodetect or fixed RC/RL/RL_LED mode (max load is reduced in RL_LED)"),
    ],

    from_zigbee: [local::fz_wiser_lighting_ballast_configuration()],
    to_zigbee: [tz::ballast_config(), local::tz_wiser_dimmer_mode()],

    extend: [
        custom_cluster("lightingBallastCfg", 769, #{ "wiserControlMode": #{ id: 57344, type: 48, manufacturer_code: 4190 } }),
        light(#{ power_on_behavior: false, configure_reporting: true, level_config: #{} }),
    ],
});
