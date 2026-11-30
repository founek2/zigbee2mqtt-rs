// HOBEIAN ZG-205ZL — 24Ghz/5.8GHz human presence sensor
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-205ZL").

device(#{
    zigbee_model: ["ZG-205ZL"],
    fingerprint: [
        #{ model_id: "TS0225", manufacturer_name: "_TZE200_hl0ss9oa" },
        #{ model_id: "CK-BL702-MWS-01(7016)", manufacturer_name: "ZGAF-205L" },
        #{ model_id: "TS0225", manufacturer_name: "_TZE200_y4mdop0b" },
    ],
    model: "ZG-205ZL",
    vendor: "HOBEIAN",
    description: "24Ghz/5.8GHz human presence sensor",

    exposes: [
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::enum_("motion_state", access::STATE, ["none", "large", "small", "static"]).with_description("Motion state"),
        e::illuminance(),
        e::numeric("fading_time", access::STATE_SET).with_unit("s").with_description("Presence keep time").with_value_min(0).with_value_max(3600).with_value_step(1),
        e::numeric("large_motion_detection_distance", access::STATE_SET).with_unit("m").with_description("Large motion detection distance").with_value_min(0).with_value_max(10).with_value_step(0.01),
        e::numeric("large_motion_detection_sensitivity", access::STATE_SET).with_description("Large motion detection sensitivity").with_value_min(0).with_value_max(10).with_value_step(1),
        e::numeric("small_motion_detection_distance", access::STATE_SET).with_unit("m").with_description("Small motion detection distance").with_value_min(0).with_value_max(6).with_value_step(0.01),
        e::numeric("small_motion_detection_sensitivity", access::STATE_SET).with_description("Small motion detection sensitivity").with_value_min(0).with_value_max(10).with_value_step(1),
        e::numeric("static_detection_distance", access::STATE_SET).with_unit("m").with_description("Static detection distance").with_value_min(0).with_value_max(6).with_value_step(0.01),
        e::numeric("static_detection_sensitivity", access::STATE_SET).with_description("Static detection sensitivity").with_value_min(0).with_value_max(10).with_value_step(1),
        e::enum_("mode", access::STATE_SET, ["off", "arm", "alarm", "doorbell"]).with_description("Working mode"),
        e::enum_("alarm_volume", access::STATE_SET, ["mute", "low", "medium", "high"]).with_description("Alarm volume"),
        e::numeric("alarm_time", access::STATE_SET).with_unit("m").with_description("Alarm time").with_value_min(1).with_value_max(60).with_value_step(1),
        e::binary("light_mode", access::STATE_SET, "ON", "OFF").with_description("LED indicator mode"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "presence", "trueFalse1"],
            [20, "illuminance", "raw"],
            [11, "motion_state", #{ lookup: #{ "none": tuya::enum_(0), "large": tuya::enum_(1), "small": tuya::enum_(2), "static": tuya::enum_(3), "far": tuya::enum_(4), "near": tuya::enum_(5) } }],
            [12, "fading_time", "raw"],
            [13, "large_motion_detection_distance", "divideBy100"],
            [15, "large_motion_detection_sensitivity", "raw"],
            [14, "small_motion_detection_distance", "divideBy100"],
            [16, "small_motion_detection_sensitivity", "raw"],
            [103, "static_detection_distance", "divideBy100"],
            [104, "static_detection_sensitivity", "raw"],
            [105, "mode", #{ lookup: #{ "arm": tuya::enum_(0), "off": tuya::enum_(1), "alarm": tuya::enum_(2), "doorbell": tuya::enum_(3) } }],
            [102, "alarm_volume", #{ lookup: #{ "low": tuya::enum_(0), "medium": tuya::enum_(1), "high": tuya::enum_(2), "mute": tuya::enum_(3) } }],
            [101, "alarm_time", "raw"],
            [24, "light_mode", "onOff"],
        ]),
    ],
});
