// Tuya SZR07U — 24GHz millimeter wave radar
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "SZR07U").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_muvkrjr5" },
    ],
    model: "SZR07U",
    vendor: "Tuya",
    description: "24GHz millimeter wave radar",

    exposes: [
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::numeric("detection_range", access::STATE_SET).with_unit("m").with_description("Maximum range").with_value_min(1.5).with_value_max(6).with_value_step(0.75),
        e::numeric("radar_sensitivity", access::STATE_SET).with_description("Sensitivity of the radar").with_value_min(68).with_value_max(90).with_value_step(1),
        e::numeric("target_distance", access::STATE).with_unit("cm").with_description("Distance of detected target").with_value_min(0).with_value_max(1000).with_value_step(1),
        e::binary("indicator", access::STATE_SET, "ON", "OFF").with_description("LED indicator"),
        e::numeric("fading_time", access::STATE_SET).with_unit("s").with_description("Fading time").with_value_min(3).with_value_max(1799).with_value_step(1),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "presence", "trueFalse1"],
            [13, "detection_range", "divideBy100"],
            [16, "radar_sensitivity", "raw"],
            [19, "target_distance", "raw"],
            [101, "indicator", "onOff"],
            [102, (), ()],
            [103, "fading_time", "raw"],
        ]),
    ],
});
