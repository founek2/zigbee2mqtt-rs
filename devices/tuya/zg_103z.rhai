// Tuya ZG-103Z — Vibration sensor
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-103Z").

device(#{
    zigbee_model: ["ZG-103Z"],
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_iba1ckek" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_hggxgsjj" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_afycb3cg" },
    ],
    model: "ZG-103Z",
    vendor: "Tuya",
    description: "Vibration sensor",

    exposes: [
        e::binary("vibration", access::STATE, true, false).with_description("Indicates whether the device detected vibration"),
        e::binary("tilt", access::STATE, true, false).with_description("Indicates whether the device detected tilt"),
        e::numeric("x", access::STATE).with_label("Accel. X Component").with_description("Gravitational acceleration component along the X-axis").with_value_min(-128).with_value_max(127).with_value_step(1),
        e::numeric("y", access::STATE).with_label("Accel. Y Component").with_description("Gravitational acceleration component along the Y-axis").with_value_min(-128).with_value_max(127).with_value_step(1),
        e::numeric("z", access::STATE).with_label("Accel. Z Component").with_description("Gravitational acceleration component along the Z-axis").with_value_min(-128).with_value_max(127).with_value_step(1),
        e::battery(),
        e::enum_("sensitivity", access::STATE_SET, ["low", "middle", "high"]).with_description("Vibration detection sensitivity"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "vibration", "trueFalseEnum1"],
            [7, "tilt", "trueFalseEnum1"],
            [101, "x", "twosComplement8Bit"],
            [102, "y", "twosComplement8Bit"],
            [103, "z", "twosComplement8Bit"],
            [104, "sensitivity", #{ lookup: #{ "low": tuya::enum_(0), "middle": tuya::enum_(1), "high": tuya::enum_(2) } }],
            [105, "battery", "raw"],
        ]),
    ],
});
