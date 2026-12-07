// HOBEIAN ZG-204ZX — 24Ghz millimeter wave and T&H sensor
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-204ZX").

device(#{
    zigbee_model: ["ZG-204ZX"],
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_w0ap83qu" },
    ],
    model: "ZG-204ZX",
    vendor: "HOBEIAN",
    description: "24Ghz millimeter wave and T&H sensor",

    exposes: [
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::illuminance(),
        e::temperature(),
        e::humidity(),
        e::enum_("temperature_unit", access::STATE_SET, ["celsius", "fahrenheit"]).with_description("Temperature unit"),
        e::numeric("temperature_calibration", access::STATE_SET).with_unit("°C").with_description("Temperature calibration").with_value_min(-2).with_value_max(2).with_value_step(0.1),
        e::numeric("humidity_calibration", access::STATE_SET).with_unit("%").with_description("Humidity calibration").with_value_min(-30).with_value_max(30).with_value_step(1),
        e::battery(),
        e::numeric("fading_time", access::STATE_SET).with_unit("s").with_description("Presence keep time").with_value_min(0).with_value_max(28800).with_value_step(1),
        e::binary("indicator", access::STATE_SET, "ON", "OFF").with_description("LED indicator mode"),
        e::numeric("illuminance_interval", access::STATE_SET).with_unit("minutes").with_description("Light sensing sampling(refresh and update only while active)").with_value_min(1).with_value_max(720).with_value_step(1),
        e::numeric("detection_distance", access::STATE_SET).with_unit("m").with_description("Detection distance").with_value_min(0).with_value_max(5).with_value_step(0.01),
        e::numeric("motion_detection_sensitivity", access::STATE_SET).with_description("Motion detection sensitivity").with_value_min(0).with_value_max(10).with_value_step(1),
        e::numeric("static_detection_sensitivity", access::STATE_SET).with_description("Static detection sensitivity").with_value_min(0).with_value_max(10).with_value_step(1),
        e::binary("anti_interference", access::STATE_SET, "ON", "OFF").with_description("Anti interference function"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "presence", "trueFalse1"],
            [106, "illuminance", "raw"],
            [102, "fading_time", "raw"],
            [103, "anti_interference", "onOff"],
            [4, "detection_distance", "divideBy100"],
            [2, "static_detection_sensitivity", "raw"],
            [123, "motion_detection_sensitivity", "raw"],
            [108, "indicator", "onOff"],
            [110, "battery", "raw"],
            [111, "temperature", #{ from: |v, meta| {
                let raw = v / 10.0;
                precision_round(if meta.state.temperature_unit == "fahrenheit" { (raw - 32.0) * 5.0 / 9.0 } else { raw }, 2)
            } }],
            [101, "humidity", "raw"],
            [109, "temperature_unit", "temperatureUnit"],
            [105, "temperature_calibration", "divideBy10"],
            [104, "humidity_calibration", "raw"],
            [107, "illuminance_interval", "raw"],
        ]),
    ],
});
