// Tuya YXZBRB58 — Smart human presence sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "YXZBRB58").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_sooucan5" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_oqtpvx51" },
    ],
    model: "YXZBRB58",
    vendor: "Tuya",
    description: "Smart human presence sensor",

    exposes: [
        e::illuminance(),
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::numeric("target_distance", access::STATE).with_unit("m").with_description("Distance to target"),
        e::numeric("radar_sensitivity", access::STATE_SET).with_description("Sensitivity of the radar").with_value_min(0).with_value_max(9).with_value_step(1),
        e::numeric("minimum_range", access::STATE_SET).with_unit("m").with_description("Minimum range").with_value_min(0).with_value_max(10).with_value_step(0.1),
        e::numeric("maximum_range", access::STATE_SET).with_unit("m").with_description("Maximum range").with_value_min(0).with_value_max(10).with_value_step(0.1),
        e::numeric("detection_delay", access::STATE_SET).with_unit("s").with_description("Detection delay").with_value_min(0).with_value_max(10).with_value_step(0.1),
        e::numeric("fading_time", access::STATE_SET).with_unit("s").with_description("Fading time").with_value_min(0).with_value_max(1500).with_value_step(1),
        e::enum_("radar_scene", access::STATE_SET, ["default", "bathroom", "bedroom", "sleeping", "unknown"]).with_description("Presets for sensitivity for presence and movement"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "presence", "trueFalse1"],
            [2, "radar_sensitivity", "raw"],
            [3, "minimum_range", "divideBy100"],
            [4, "maximum_range", "divideBy100"],
            [101, "illuminance", "raw"],
            [102, "detection_delay", "divideBy10"],
            [103, "fading_time", "divideBy10"],
            [104, "radar_scene", #{ lookup: #{ "default": tuya::enum_(0), "bathroom": tuya::enum_(1), "bedroom": tuya::enum_(2), "sleeping": tuya::enum_(3), "unknown": tuya::enum_(4) } }],
            [105, "target_distance", "divideBy100"],
        ]),
    ],
});
