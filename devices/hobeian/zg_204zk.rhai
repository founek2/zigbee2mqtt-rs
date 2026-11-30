// HOBEIAN ZG-204ZK — 24Ghz human presence sensor
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-204ZK").

device(#{
    zigbee_model: ["ZG-204ZK", "AY-204ZX"],
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ka8l86iu" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_zbfmvj13" },
    ],
    model: "ZG-204ZK",
    vendor: "HOBEIAN",
    description: "24Ghz human presence sensor",
    white_label: [
        #{ vendor: "AOYAN", model: "AY-204ZX", description: "24Ghz millimeter wave and T&H sensor", fingerprint: [#{ model_id: "AY-204ZX", manufacturer_name: "AOYAN" }] },
    ],

    exposes: [
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::battery(),
        e::numeric("fading_time", access::STATE_SET).with_unit("s").with_description("Presence keep time").with_value_min(10).with_value_max(28800).with_value_step(1),
        e::numeric("detection_distance", access::STATE_SET).with_unit("m").with_description("Detection distance").with_value_min(0).with_value_max(5).with_value_step(0.01),
        e::numeric("static_detection_sensitivity", access::STATE_SET).with_description("Static detection sensitivity").with_value_min(0).with_value_max(10).with_value_step(1),
        e::numeric("motion_detection_sensitivity", access::STATE_SET).with_description("Motion detection sensitivity").with_value_min(0).with_value_max(10).with_value_step(1),
        e::binary("indicator", access::STATE_SET, "ON", "OFF").with_description("LED indicator mode"),
        e::binary("anti_interference", access::STATE_SET, "ON", "OFF").with_description("Anti interference function"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "presence", "trueFalse1"],
            [102, "fading_time", "raw"],
            [4, "detection_distance", "divideBy100"],
            [2, "static_detection_sensitivity", "raw"],
            [107, "indicator", "onOff"],
            [123, "motion_detection_sensitivity", "raw"],
            [121, "battery", "raw"],
            [122, "anti_interference", "onOff"],
        ]),
    ],
});
