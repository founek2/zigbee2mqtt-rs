// Tuya ZY-M100-24G — 24G MmWave radar human presence motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZY-M100-24G").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_ijxvkhd0" },
    ],
    model: "ZY-M100-24G",
    vendor: "Tuya",
    description: "24G MmWave radar human presence motion sensor",
    multi_endpoint: true,

    exposes: [
        e::enum_("state", access::STATE, ["none", "presence", "move"]).with_description("Presence state"),
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::numeric("distance", access::STATE).with_unit("m").with_description("Target distance"),
        e::illuminance(),
        e::numeric("motion_sensitivity", access::STATE_SET).with_description("Motion sensitivity").with_category("config").with_value_min(1).with_value_max(10).with_value_step(1),
        e::numeric("presence_sensitivity", access::STATE_SET).with_description("Presence sensitivity").with_category("config").with_value_min(1).with_value_max(10).with_value_step(1),
        e::numeric("max_range", access::STATE_SET).with_unit("m").with_description("Maximum range").with_category("config").with_value_min(1.5).with_value_max(5.5).with_value_step(1),
        e::numeric("presence_timeout", access::STATE_SET).with_unit("s").with_description("Presence timeout").with_value_min(1).with_value_max(1500).with_value_step(1),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [112, "presence", "trueFalse1"],
            [106, "motion_sensitivity", "divideBy10FromOnly"],
            [111, "presence_sensitivity", "divideBy10FromOnly"],
            [107, "max_range", "divideBy100"],
            [109, "distance", "divideBy100"],
            [110, "presence_timeout", "raw"],
            [104, "illuminance", "raw"],
            [102, "illuminance_treshold_max", "raw"],
            [103, "illuminance_treshold_min", "raw"],
            [105, "state", #{ lookup: #{ "none": 0, "presence": 1, "move": 2 } }],
        ]),
    ],
});
