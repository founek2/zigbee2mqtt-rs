// Dongguan Pinjia Technology Co.,LTD. PJ3201A — Human Presence Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "PJ3201A").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_eaulras5" },
    ],
    model: "PJ3201A",
    vendor: "Dongguan Pinjia Technology Co.,LTD.",
    description: "Human Presence Sensor",

    exposes: [
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence. Will be true also when movement (occupancy) is detected."),
        e::occupancy().with_description("Indicates whether the device detected movement. Will be true when movement. Can remain true even if the target left the detection range. In this case presence will be reset to false reliably."),
        e::numeric("closest_target_distance", access::STATE).with_unit("m").with_description("the target distance away from the sensor"),
        e::numeric("movement_timeout", access::STATE_SET).with_unit("s").with_description("Timeout until the movement (occupancy) is reset when no further movement is detected. (Occupancy -> None)").with_value_min(0).with_value_max(43200).with_value_step(1),
        e::numeric("idle_timeout", access::STATE_SET).with_unit("s").with_description("Timeout until the presence is reset when no further presence is detected (Presence -> None)").with_value_min(0).with_value_max(43200).with_value_step(1),
        e::illuminance(),
        e::numeric("far_movement_sensitivity", access::STATE_SET).with_description("the moving detecting sensitivity 1 meter away").with_value_min(0).with_value_max(10).with_value_step(1),
        e::numeric("near_movement_sensitivity", access::STATE_SET).with_description("the moving detecting sensitivity  within 1 meter").with_value_min(0).with_value_max(10).with_value_step(1),
        e::numeric("near_presence_sensitivity", access::STATE_SET).with_description("the presence detecting sensitivity  within 1 meter").with_value_min(0).with_value_max(10).with_value_step(1),
        e::numeric("far_presence_sensitivity", access::STATE_SET).with_description("the presence detecting sensitivity  1 meter away").with_value_min(0).with_value_max(10).with_value_step(1),
        e::numeric("closest_detection_distance", access::STATE_SET).with_unit("m").with_description("The closest distance that can be detected").with_value_min(0.1).with_value_max(7).with_value_step(0.1),
        e::numeric("largest_movement_detection_distance", access::STATE_SET).with_unit("m").with_description("The farthest distance that can be detected (moving)").with_value_min(0.1).with_value_max(7).with_value_step(0.1),
        e::numeric("largest_presence_detection_distance", access::STATE_SET).with_unit("m").with_description("The farthest distance that can be detected (present)").with_value_min(0.1).with_value_max(7).with_value_step(0.1),
        e::binary("restore_factory", access::STATE_SET, "ON", "OFF").with_description("restore_factory"),
        e::binary("led_indicator", access::STATE_SET, "ON", "OFF").with_description("turn on or off the led "),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [104, "presence", "trueFalse1"],
            [112, "occupancy", "trueFalseInvert"],
            [9, "closest_target_distance", "divideBy100"],
            [101, "movement_timeout", "raw"],
            [102, "idle_timeout", "raw"],
            [103, "illuminance", "divideBy10"],
            [105, "far_movement_sensitivity", "raw"],
            [110, "near_movement_sensitivity", "raw"],
            [109, "near_presence_sensitivity", "raw"],
            [111, "far_presence_sensitivity", "raw"],
            [3, "closest_detection_distance", "divideBy100"],
            [4, "largest_movement_detection_distance", "divideBy100"],
            [108, "largest_presence_detection_distance", "divideBy100"],
            [106, "restore_factory", #{ lookup: #{ "ON": false, "OFF": true } }],
            [107, "led_indicator", #{ lookup: #{ "ON": false, "OFF": true } }],
        ]),
    ],
});
