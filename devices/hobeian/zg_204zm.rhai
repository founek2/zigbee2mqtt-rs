// HOBEIAN ZG-204ZM — PIR 24Ghz human presence sensor
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-204ZM").

device(#{
    zigbee_model: ["ZG-204ZM", "AY205Z"],
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_2aaelwxk" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_kb5noeto" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_tyffvoij" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_yflzeeqj" },
    ],
    model: "ZG-204ZM",
    vendor: "HOBEIAN",
    description: "PIR 24Ghz human presence sensor",
    white_label: [
        #{ vendor: "AOYAN", model: "AY205Z", description: "PIR 24Ghz human presence sensor", fingerprint: [#{ model_id: "AY205Z", manufacturer_name: "AOYAN" }, #{ manufacturer_name: "AOYAN" }] },
    ],

    exposes: [
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::enum_("motion_state", access::STATE, ["none", "large", "small", "static"]).with_description("Motion state"),
        e::battery(),
        e::numeric("fading_time", access::STATE_SET).with_unit("s").with_description("Presence keep time").with_value_min(0).with_value_max(28800).with_value_step(1),
        e::numeric("static_detection_distance", access::STATE_SET).with_unit("m").with_description("Static detection distance").with_value_min(0).with_value_max(6).with_value_step(0.01),
        e::numeric("static_detection_sensitivity", access::STATE_SET).with_description("Static detection sensitivity").with_value_min(0).with_value_max(10).with_value_step(1),
        e::binary("indicator", access::STATE_SET, "ON", "OFF").with_description("LED indicator mode"),
        e::enum_("motion_detection_mode", access::STATE_SET, ["only_pir", "pir_and_radar", "only_radar"]).with_description("Motion detection mode (Firmware version>=0122052017)"),
        e::numeric("motion_detection_sensitivity", access::STATE_SET).with_description("Motion detection sensitivity (Firmware version>=0122052017)").with_value_min(0).with_value_max(10).with_value_step(1),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "presence", "trueFalse1"],
            [2, "static_detection_sensitivity", "raw"],
            [4, "static_detection_distance", "divideBy100"],
            [101, "motion_state", #{ lookup: #{ "none": tuya::enum_(0), "large": tuya::enum_(1), "small": tuya::enum_(2), "static": tuya::enum_(3) } }],
            [102, "fading_time", "raw"],
            [106, "illuminance", "raw"],
            [107, "indicator", "onOff"],
            [121, "battery", "raw"],
            [122, "motion_detection_mode", #{ lookup: #{ "only_pir": tuya::enum_(0), "pir_and_radar": tuya::enum_(1), "only_radar": tuya::enum_(2) } }],
            [123, "motion_detection_sensitivity", "raw"],
        ]),
        illuminance(#{ reporting: false }),
    ],
});
