// Tuya ZY-M100-S_1 — Mini human breathe sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZY-M100-S_1").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_sxm7l9xa" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_e5m9c5hl" },
    ],
    model: "ZY-M100-S_1",
    vendor: "Tuya",
    description: "Mini human breathe sensor",
    white_label: [
        #{ vendor: "Wenzhi", model: "WZ-M100-W", description: "Human presence sensor", fingerprint: [#{ manufacturer_name: "_TZE204_e5m9c5hl" }] },
    ],

    exposes: [
        e::illuminance(),
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::numeric("target_distance", access::STATE).with_unit("m").with_description("Distance to target"),
        e::numeric("radar_sensitivity", access::STATE_SET).with_description("sensitivity of the radar").with_value_min(0).with_value_max(9).with_value_step(1),
        e::numeric("minimum_range", access::STATE_SET).with_unit("m").with_description("Minimum range").with_value_min(0).with_value_max(9.5).with_value_step(0.15),
        e::numeric("maximum_range", access::STATE_SET).with_unit("m").with_description("Maximum range").with_value_min(0).with_value_max(9.5).with_value_step(0.15),
        e::numeric("detection_delay", access::STATE_SET).with_unit("s").with_description("Detection delay").with_value_min(0).with_value_max(10).with_value_step(0.1),
        e::numeric("fading_time", access::STATE_SET).with_unit("s").with_description("Fading time").with_value_min(0.5).with_value_max(1500).with_value_step(1),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [104, "illuminance", "raw"],
            [105, "presence", "trueFalse1"],
            [106, "radar_sensitivity", "raw"],
            [107, "maximum_range", "divideBy100"],
            [108, "minimum_range", "divideBy100"],
            [109, "target_distance", "divideBy100"],
            [110, "fading_time", "divideBy10"],
            [111, "detection_delay", "divideBy10"],
        ]),
    ],
});
