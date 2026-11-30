// Tuya rtsc11r — 5.8G human presence sensor with relay
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "rtsc11r").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_mhxn2jso" },
    ],
    model: "rtsc11r",
    vendor: "Tuya",
    description: "5.8G human presence sensor with relay",

    exposes: [
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::illuminance(),
        e::numeric("detection_delay", access::STATE_SET).with_unit("s").with_description("Detection delay").with_value_min(0).with_value_max(10).with_value_step(0.1),
        e::numeric("detection_distance", access::STATE).with_unit("cm").with_description("Distance of detected person").with_value_min(0).with_value_max(1000).with_value_step(1),
        e::numeric("sensitivity", access::STATE_SET).with_description("Detection sensitivity").with_value_min(0).with_value_max(10).with_value_step(1),
        e::numeric("keep_time", access::STATE_SET).with_unit("s").with_description("Detection keep time").with_value_min(5).with_value_max(3600).with_value_step(1),
        e::numeric("minimum_range", access::STATE_SET).with_unit("m").with_description("Minimum detection range").with_value_min(0).with_value_max(1000).with_value_step(50),
        e::numeric("maximum_range", access::STATE_SET).with_unit("m").with_description("Maximum detection range").with_value_min(50).with_value_max(1000).with_value_step(50),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "presence", "trueFalse1"],
            [12, "detection_delay", "divideBy10"],
            [19, "detection_distance", "raw"],
            [20, "illuminance", "raw"],
            [101, "sensitivity", "divideBy10"],
            [102, "keep_time", "raw"],
            [111, "minimum_range", "divideBy100"],
            [112, "maximum_range", "divideBy100"],
        ]),
    ],
});
