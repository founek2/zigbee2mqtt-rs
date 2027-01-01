// Tuya TLC2206 — Water level sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TLC2206").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_lvkk0hdg" },
    ],
    model: "TLC2206",
    vendor: "Tuya",
    description: "Water level sensor",
    version: "0.0.1",

    exposes: [
        e::enum_("liquid_state", access::STATE, ["low", "normal", "high"]).with_description("Liquid level status"),
        e::numeric("liquid_level_percent", access::STATE).with_unit("%").with_description("Liquid level ratio"),
        e::numeric("liquid_depth", access::STATE).with_unit("m").with_description("Liquid depth"),
        e::numeric("min_set", access::STATE_SET).with_unit("%").with_description("Liquid minimum percentage").with_category("config").with_value_min(0).with_value_max(100).with_value_step(1),
        e::numeric("max_set", access::STATE_SET).with_unit("%").with_description("Liquid maximum percentage").with_category("config").with_value_min(0).with_value_max(100).with_value_step(1),
        e::numeric("liquid_depth_max", access::STATE_SET).with_unit("m").with_description("Distance from sensor to liquid surface").with_category("config").with_value_min(0.1).with_value_max(2).with_value_step(0.001),
        e::numeric("installation_height", access::STATE_SET).with_unit("m").with_description("Distance from sensor to bottom of the tank").with_category("config").with_value_min(0.1).with_value_max(3).with_value_step(0.001),
    ],

    extend: [
        force_power_source("Mains (single phase)"),
        tuya::base(#{ force_time_updates: true, query_on_configure: true }),
        tuya::datapoints([
            [1, "liquid_state", "level"],
            [2, "liquid_depth", "divideBy100"],
            [7, "max_set", "raw"],
            [8, "min_set", "raw"],
            [19, "installation_height", "divideBy1000"],
            [21, "liquid_depth_max", "divideBy1000"],
            [22, "liquid_level_percent", "raw"],
        ]),
    ],
});
