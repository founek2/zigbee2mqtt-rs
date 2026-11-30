// Tuya ZD24_Presence_Sensor — PIR 24GHz human presence sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZD24_Presence_Sensor").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_bw4ayyeh" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_bw4ayyeh" },
    ],
    model: "ZD24_Presence_Sensor",
    vendor: "Tuya",
    description: "PIR 24GHz human presence sensor",

    exposes: [
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::illuminance(),
        e::battery(),
        e::enum_("motion_state", access::STATE, ["none", "static", "small", "large"]).with_description("Human body motion state"),
        e::numeric("distance", access::STATE).with_unit("m").with_description("Target distance"),
        e::binary("init", access::STATE_SET, "ON", "OFF").with_description("Initialize"),
        e::numeric("fading_time", access::STATE_SET).with_unit("s").with_description("Presence keep time").with_value_min(10).with_value_max(3600).with_value_step(1),
        e::numeric("motion_detection_sensitivity", access::STATE_SET).with_description("Motion detection sensitivity").with_value_min(1).with_value_max(10).with_value_step(1),
        e::numeric("static_detection_sensitivity", access::STATE_SET).with_description("Static detection sensitivity").with_value_min(1).with_value_max(10).with_value_step(1),
        e::enum_("motion_detection_mode", access::STATE_SET, ["pir_and_radar", "only_radar", "pir_or_radar"]).with_description("Motion detection mode"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "presence", "trueFalse1"],
            [4, "distance", "raw"],
            [11, "motion_state", #{ lookup: #{ "none": tuya::enum_(0), "static": tuya::enum_(1), "small": tuya::enum_(2), "large": tuya::enum_(3) } }],
            [12, "fading_time", "raw"],
            [15, "motion_detection_sensitivity", "raw"],
            [16, "static_detection_sensitivity", "raw"],
            [20, "illuminance", "raw"],
            [81, "battery", "raw"],
            [101, "init", "onOff"],
            [102, "motion_detection_mode", "raw"],
        ]),
    ],
});
