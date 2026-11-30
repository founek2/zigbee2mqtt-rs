// Tuya RT_ZCZ03Z — Human presence sensor 24G
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "RT_ZCZ03Z").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_uxllnywp" },
    ],
    model: "RT_ZCZ03Z",
    vendor: "Tuya",
    description: "Human presence sensor 24G",

    exposes: [
        e::illuminance(),
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::numeric("detection_distance_max", access::STATE_SET).with_unit("cm").with_description("Max detection distance").with_value_min(0).with_value_max(840).with_value_step(1),
        e::numeric("detection_distance_min", access::STATE_SET).with_unit("cm").with_description("Min detection distance").with_value_min(0).with_value_max(840).with_value_step(1),
        e::numeric("target_distance", access::STATE).with_unit("cm").with_description("Distance to target"),
        e::numeric("fading_time", access::STATE_SET).with_unit("s").with_description("Delay time").with_value_min(1).with_value_max(59).with_value_step(1),
        e::numeric("presence_sensitivity", access::STATE_SET).with_description("Presence sensitivity").with_value_min(1).with_value_max(10).with_value_step(1),
        e::binary("indicator", access::STATE_SET, "ON", "OFF").with_description("LED Indicator"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "presence", #{ true_false: 4 }],
            [101, "target_distance", "raw"],
            [102, "illuminance", "raw"],
            [103, "fading_time", "raw"],
            [104, "indicator", "onOff"],
            [107, "detection_distance_max", "raw"],
            [108, "detection_distance_min", "raw"],
            [111, "presence_sensitivity", "raw"],
        ]),
    ],
});
