// Tuya ZY-M100-24GV2 — 24G MmWave radar human presence motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZY-M100-24GV2").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_7gclukjs" },
    ],
    model: "ZY-M100-24GV2",
    vendor: "Tuya",
    description: "24G MmWave radar human presence motion sensor",

    exposes: [
        e::enum_("state", access::STATE, ["none", "presence", "move"]).with_description("Presence state sensor"),
        e::binary("presence", access::STATE, true, false).with_description("Occupancy"),
        e::numeric("distance", access::STATE).with_unit("m").with_description("Target distance"),
        e::illuminance().with_description("Illuminance sensor"),
        e::numeric("move_sensitivity", access::STATE_SET).with_description("Motion Sensitivity").with_value_min(0).with_value_max(10).with_value_step(1),
        e::numeric("presence_sensitivity", access::STATE_SET).with_description("Presence Sensitivity").with_value_min(0).with_value_max(10).with_value_step(1),
        e::numeric("detection_distance_min", access::STATE_SET).with_unit("m").with_description("Minimum range").with_value_min(0).with_value_max(8.25).with_value_step(0.75),
        e::numeric("detection_distance_max", access::STATE_SET).with_unit("m").with_description("Maximum range").with_value_min(0.75).with_value_max(9).with_value_step(0.75),
        e::numeric("presence_timeout", access::STATE_SET).with_unit("s").with_description("Fade time").with_value_min(1).with_value_max(1500).with_value_step(1),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [104, "presence", "trueFalse1"],
            [2, "move_sensitivity", "raw"],
            [102, "presence_sensitivity", "raw"],
            [3, "detection_distance_min", "divideBy100"],
            [4, "detection_distance_max", "divideBy100"],
            [9, "distance", "divideBy10"],
            [105, "presence_timeout", "raw"],
            [103, "illuminance", "raw"],
            [1, "state", #{ lookup: #{ "none": 0, "presence": 1, "move": 2 } }],
        ]),
    ],
});
