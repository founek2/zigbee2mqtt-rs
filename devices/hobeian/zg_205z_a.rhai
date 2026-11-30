// HOBEIAN ZG-205Z/A — 5.8Ghz/24Ghz Human presence sensor
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-205Z/A").

device(#{
    fingerprint: [
        #{ model_id: "TS0225", manufacturer_name: "_TZE200_2aaelwxk" },
        #{ model_id: "TS0225", manufacturer_name: "_TZE200_crq3r3la" },
        #{ model_id: "CK-BL702-MWS-01(7016)", manufacturer_name: "HOBEIAN" },
        #{ model_id: "CK-BL702-MWS-01(7016)", manufacturer_name: "_TZE200_crq3r3la" },
    ],
    model: "ZG-205Z/A",
    vendor: "HOBEIAN",
    description: "5.8Ghz/24Ghz Human presence sensor",

    exposes: [
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::enum_("motion_state", access::STATE, ["none", "small", "medium", "large", "far", "near"]).with_description("State of the motion"),
        e::numeric("target_distance", access::STATE).with_unit("m").with_description("Distance to target"),
        e::illuminance(),
        e::numeric("large_motion_detection_sensitivity", access::STATE_SET).with_description("Motion detection sensitivity").with_value_min(0).with_value_max(10).with_value_step(1),
        e::numeric("large_motion_detection_distance", access::STATE_SET).with_unit("m").with_description("Motion detection distance").with_value_min(0).with_value_max(10).with_value_step(0.01),
        e::numeric("fading_time", access::STATE_SET).with_unit("s").with_description("For how much time presence should stay true after detecting it").with_value_min(0).with_value_max(28800).with_value_step(1),
        e::numeric("medium_motion_detection_distance", access::STATE_SET).with_unit("m").with_description("Medium motion detection distance").with_value_min(0).with_value_max(6).with_value_step(0.01),
        e::numeric("medium_motion_detection_sensitivity", access::STATE_SET).with_description("Medium motion detection sensitivity").with_value_min(0).with_value_max(10).with_value_step(1),
        e::binary("indicator", access::STATE_SET, "ON", "OFF").with_description("LED Indicator"),
        e::numeric("small_detection_distance", access::STATE_SET).with_unit("m").with_description("Small detection distance").with_value_min(0).with_value_max(6).with_value_step(0.01),
        e::numeric("small_detection_sensitivity", access::STATE_SET).with_description("Small detection sensitivity").with_value_min(0).with_value_max(10).with_value_step(1),
        e::numeric("minimum_range", access::STATE_SET).with_unit("m").with_description("Minimum range").with_value_min(0).with_value_max(6).with_value_step(0.01),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "presence", "trueFalse1"],
            [2, "large_motion_detection_sensitivity", "raw"],
            [4, "large_motion_detection_distance", "divideBy100"],
            [101, "motion_state", #{ lookup: #{ "none": tuya::enum_(0), "large": tuya::enum_(1), "medium": tuya::enum_(2), "small": tuya::enum_(3), "far": tuya::enum_(4), "near": tuya::enum_(5) } }],
            [102, "fading_time", "raw"],
            [104, "medium_motion_detection_distance", "divideBy100"],
            [105, "medium_motion_detection_sensitivity", "raw"],
            [106, "illuminance", "raw"],
            [107, "indicator", "onOff"],
            [108, "small_detection_distance", "divideBy100"],
            [109, "small_detection_sensitivity", "raw"],
            [122, "target_distance", "divideBy100"],
            [123, "minimum_range", "divideBy100"],
        ]),
    ],
});
