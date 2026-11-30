// Wenzhi WZ-M100 — Human presence sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "WZ-M100").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_laokfqwu" },
    ],
    model: "WZ-M100",
    vendor: "Wenzhi",
    description: "Human presence sensor",

    exposes: [
        e::illuminance(),
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::numeric("target_distance", access::STATE).with_unit("m").with_description("Distance to target").with_value_min(0).with_value_max(10).with_value_step(0.01),
        e::numeric("sensitivity", access::STATE_SET).with_description("sensitivity of the radar").with_value_min(1).with_value_max(9).with_value_step(1),
        e::numeric("minimum_range", access::STATE_SET).with_unit("m").with_description("minimum detection range").with_value_min(0).with_value_max(10).with_value_step(0.1),
        e::numeric("maximum_range", access::STATE_SET).with_unit("m").with_description("maximum detection range").with_value_min(0).with_value_max(10).with_value_step(0.1),
        e::numeric("interval_time", access::STATE_SET).with_unit("s").with_description("interval_time").with_value_min(1).with_value_max(3600).with_value_step(1),
        e::numeric("detection_delay", access::STATE_SET).with_unit("s").with_description("detection delay").with_value_min(0).with_value_max(10).with_value_step(0.1),
        e::numeric("fading_time", access::STATE_SET).with_unit("s").with_description("presence timeout").with_value_min(5).with_value_max(1500).with_value_step(5),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "presence", "trueFalse1"],
            [2, "sensitivity", "raw"],
            [3, "minimum_range", "divideBy100"],
            [4, "maximum_range", "divideBy100"],
            [9, "target_distance", "divideBy100"],
            [103, "illuminance", "raw"],
            [104, "interval_time", "raw"],
            [105, "detection_delay", "divideBy10"],
            [106, "fading_time", "divideBy10"],
        ]),
    ],
});
