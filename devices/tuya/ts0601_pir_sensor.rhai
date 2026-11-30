// Tuya TS0601-PIR-Sensor — PIR 24GHz human presence sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601-PIR-Sensor").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_juzago6i" },
    ],
    model: "TS0601-PIR-Sensor",
    vendor: "Tuya",
    description: "PIR 24GHz human presence sensor",

    exposes: [
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::illuminance(),
        e::numeric("detection_distance", access::STATE_SET).with_unit("m").with_description("Maximum detection distance").with_value_min(1).with_value_max(6),
        e::numeric("fading_time", access::STATE_SET).with_unit("s").with_description("Presence keep time").with_value_min(10).with_value_max(180).with_value_step(10),
        e::enum_("last_time", access::STATE, ["pir", "none"]).with_description("Last trigger type"),
        e::numeric("static_detection_sensitivity", access::STATE_SET).with_description("Static detection sensitivity").with_value_min(1).with_value_max(10),
        e::numeric("motion_detection_sensitivity", access::STATE_SET).with_description("Motion detection sensitivity").with_value_min(1).with_value_max(10),
    ],

    extend: [
        battery(),
        tuya::base(),
        tuya::datapoints([
            [1, "presence", "trueFalse0"],
            [4, "battery", "raw"],
            [12, "illuminance", "raw"],
            [101, "detection_distance", "raw"],
            [103, "fading_time", "raw"],
            [104, "last_time", #{ lookup: #{ "pir": 0, "none": 1 } }],
            [105, "static_detection_sensitivity", "raw"],
            [106, "motion_detection_sensitivity", "raw"],
        ]),
    ],
});
