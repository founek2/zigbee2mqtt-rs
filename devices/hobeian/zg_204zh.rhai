// HOBEIAN ZG-204ZH — PIR 24Ghz human presence sensor
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-204ZH").

device(#{
    zigbee_model: ["ZG-204ZH", "AY208Z"],
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_vuqzj1ej" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_hdih4foa" },
    ],
    model: "ZG-204ZH",
    vendor: "HOBEIAN",
    description: "PIR 24Ghz human presence sensor",
    white_label: [
        #{ vendor: "AOYAN", model: "AY208Z", description: "24G millimeter wave human presence sensor", fingerprint: [#{ model_id: "AY208Z", manufacturer_name: "AOYAN" }] },
    ],

    exposes: [
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::enum_("motion_state", access::STATE, ["none", "large", "small", "static"]).with_description("Motion state"),
        e::illuminance(),
        e::temperature(),
        e::humidity(),
        e::enum_("temperature_unit", access::STATE_SET, ["celsius", "fahrenheit"]).with_description("Temperature unit"),
        e::numeric("temperature_calibration", access::STATE_SET).with_unit("°C").with_description("Temperature calibration").with_value_min(-2).with_value_max(2).with_value_step(0.1),
        e::numeric("humidity_calibration", access::STATE_SET).with_unit("%").with_description("Humidity calibration").with_value_min(-30).with_value_max(30).with_value_step(1),
        e::battery(),
        e::numeric("fading_time", access::STATE_SET).with_unit("s").with_description("Motion keep time").with_value_min(0).with_value_max(28800).with_value_step(1),
        e::binary("indicator", access::STATE_SET, "ON", "OFF").with_description("LED indicator mode"),
        e::numeric("illuminance_interval", access::STATE_SET).with_unit("minutes").with_description("Light sensing sampling(refresh and update only while active)").with_value_min(1).with_value_max(720).with_value_step(1),
        e::numeric("static_detection_distance", access::STATE_SET).with_unit("m").with_description("Static detection distance").with_value_min(0).with_value_max(5).with_value_step(0.01),
        e::numeric("static_detection_sensitivity", access::STATE_SET).with_description("Static detection sensitivity").with_value_min(0).with_value_max(10).with_value_step(1),
        e::enum_("motion_detection_mode", access::STATE_SET, ["pir_and_radar", "pir_or_radar", "only_radar"]).with_description("Motion detection mode"),
        e::numeric("motion_detection_sensitivity", access::STATE_SET).with_description("Radar Motion detection sensitivity").with_value_min(0).with_value_max(10).with_value_step(1),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "presence", "trueFalse1"],
            [106, "illuminance", "raw"],
            [102, "fading_time", "raw"],
            [2, "static_detection_sensitivity", "raw"],
            [4, "static_detection_distance", "divideBy100"],
            [108, "indicator", "onOff"],
            [110, "battery", "raw"],
            [111, "temperature", "divideBy10"],
            [101, "humidity", "raw"],
            [109, "temperature_unit", "temperatureUnit"],
            [105, "temperature_calibration", "divideBy10"],
            [104, "humidity_calibration", "raw"],
            [107, "illuminance_interval", "raw"],
            [112, "motion_detection_mode", #{ lookup: #{ "pir_and_radar": tuya::enum_(0), "pir_or_radar": tuya::enum_(1), "only_radar": tuya::enum_(2) } }],
            [103, "motion_state", #{ lookup: #{ "none": tuya::enum_(0), "large": tuya::enum_(1), "small": tuya::enum_(2), "static": tuya::enum_(3) } }],
            [123, "motion_detection_sensitivity", "raw"],
        ]),
    ],
});
