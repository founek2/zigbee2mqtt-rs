// Tuya ZY-M100-S_2 — Mini human breathe sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZY-M100-S_2").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_qasjif9e" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_qasjif9e" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_ztqnh5cg" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_iadro9bf" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_iadro9bf" },
    ],
    model: "ZY-M100-S_2",
    vendor: "Tuya",
    description: "Mini human breathe sensor",
    white_label: [
        #{ vendor: "iHseno", model: "TY_24G_Sensor_V2", description: "Human presence sensor 24G", fingerprint: [#{ manufacturer_name: "_TZE204_ztqnh5cg" }] },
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
            [1, "presence", #{ from: |v, meta| if meta.device.manufacturer_name == "_TZE284_iadro9bf" { v == 0 } else { v == 1 } }],
            [9, "target_distance", "divideBy100"],
            [12, "illuminance", "raw"],
            [104, "illuminance", "raw"],
            [2, "radar_sensitivity", "raw"],
            [4, "maximum_range", "divideBy100"],
            [3, "minimum_range", "divideBy100"],
            [102, "fading_time", "divideBy10"],
            [101, "detection_delay", "divideBy10"],
        ]),
    ],
});
