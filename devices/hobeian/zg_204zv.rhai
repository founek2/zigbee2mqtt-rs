// HOBEIAN ZG-204ZV — Millimeter wave motion detection
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-204ZV").

device(#{
    zigbee_model: ["ZG-204ZV", "AY204T"],
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_uli8wasj" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_grgol3xp" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_rhgsbacq" },
    ],
    model: "ZG-204ZV",
    vendor: "HOBEIAN",
    description: "Millimeter wave motion detection",
    white_label: [
        #{ vendor: "AOYAN", model: "AY204T", description: "Millimeter wave motion detection", fingerprint: [#{ model_id: "AY204T", manufacturer_name: "AOYAN" }] },
    ],

    exposes: [
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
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
        e::numeric("motion_detection_sensitivity", access::STATE_SET).with_description("The larger the value, the more sensitive it is (refresh and update only while active)").with_value_min(0).with_value_max(19).with_value_step(1),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "presence", "trueFalse1"],
            [106, "illuminance", "raw"],
            [102, "fading_time", "raw"],
            [2, "motion_detection_sensitivity", "raw"],
            [108, "indicator", "onOff"],
            [110, "battery", "raw"],
            [111, "temperature", "divideBy10"],
            [101, "humidity", "raw"],
            [109, "temperature_unit", "temperatureUnit"],
            [105, "temperature_calibration", "divideBy10"],
            [104, "humidity_calibration", "raw"],
            [107, "illuminance_interval", "raw"],
        ]),
    ],
});
