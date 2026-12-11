// TERNCY DIM003 — Color temperature dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/terncy.ts, "DIM003").

import "local";

device(#{
    fingerprint: [#{ model_id: "DIM003", manufacturer_name: "Xiaoyan" }],
    model: "DIM003",
    vendor: "TERNCY",
    description: "Color temperature dimmer",
    from_zigbee: [local::fz_dim003_light_effect()],
    to_zigbee: local::tz_dim003(),
    exposes: [
        e::numeric("rated_max_current_ma", access::STATE_SET).with_unit("mA")
            .with_description("Rated maximum current limit; setting may apply after a short delay")
            .with_value_min(120).with_value_max(4950).with_value_step(1).with_category("config"),
        e::numeric("startup_depth_calibration", access::STATE_SET)
            .with_description("Xiaoyan startup depth calibration")
            .with_value_min(0).with_value_max(5000).with_value_step(1).with_category("config"),
        e::numeric("color_temperature_range_min_kelvin", access::STATE_SET).with_unit("K")
            .with_description("Warmest color temperature limit")
            .with_value_min(1000).with_value_max(10000).with_value_step(1).with_category("config"),
        e::numeric("color_temperature_range_max_kelvin", access::STATE_SET).with_unit("K")
            .with_description("Coolest color temperature limit")
            .with_value_min(1000).with_value_max(10000).with_value_step(1).with_category("config"),
        e::binary("color_temperature_io_reversed", access::STATE_SET, true, false)
            .with_description("Reverse the cool and warm white output IO mapping").with_category("config"),
        e::enum_("light_up_curve", access::STATE_SET, ["fast_start", "uniform", "slow_start"])
            .with_description("Light-up curve").with_category("config"),
    ],
    extend: [
        local::dimmer_power_cluster(),
        local::dimmer_light_effect_cluster(),
        light(#{ color_temp: #{ range: [142, 625], startup: false }, configure_reporting: true, effect: false, power_on_behavior: false }),
    ],
});
