// Excellux ZG-104PLV — PIR motion sensor, vibration sensor, and light sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZG-104PLV").

device(#{
    fingerprint: [
        #{ model_id: "Excellux", manufacturer_name: "PIRIV01" },
    ],
    model: "ZG-104PLV",
    vendor: "Excellux",
    description: "PIR motion sensor, vibration sensor, and light sensor",

    exposes: [
        e::occupancy().with_description("Presence state, true: motion detected, false: no motion"),
        e::binary("vibration", access::STATE, true, false).with_description("Vibration state, true: vibration detected, false: no vibration"),
        e::enum_("illuminance_warning", access::STATE, ["none", "low", "high"]).with_description("Illuminance warning level"),
        e::battery(),
        e::illuminance(),
        e::numeric("vibration_count", access::STATE).with_unit("times").with_description("Vibration count detected by the vibration sensor").with_value_min(0).with_value_max(500).with_value_step(1),
        e::numeric("sampling_interval", access::STATE_SET).with_unit("s").with_description("Sampling illuminance interval").with_value_min(5).with_value_max(1200).with_value_step(5),
        e::numeric("vibration_sensitivity", access::STATE_SET).with_description("Vibration sensitivity").with_value_min(0).with_value_max(50).with_value_step(1),
        e::numeric("illuminance_v0", access::STATE_SET).with_unit("lux").with_description("Illuminance v0 threshold setting").with_value_min(0).with_value_max(10000).with_value_step(1),
        e::numeric("illuminance_v1", access::STATE_SET).with_unit("lux").with_description("Illuminance v1 threshold setting").with_value_min(0).with_value_max(10000).with_value_step(1),
        e::numeric("illuminance_calibration", access::STATE_SET).with_unit("lux").with_description("Illuminance calibration").with_value_min(-1000).with_value_max(1000).with_value_step(1),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [4, "battery", "raw"],
            [1, "occupancy", "trueFalse1"],
            [3, "vibration", "raw"],
            [6, "vibration_sensitivity", "raw"],
            [20, "illuminance", "raw"],
            [50, "vibration_count", "raw"],
            [101, "sampling_interval", "raw"],
            [104, "illuminance_v0", "raw"],
            [105, "illuminance_v1", "raw"],
            [106, "illuminance_calibration", "raw"],
            [107, "illuminance_warning", #{ lookup: #{ "none": tuya::enum_(0), "low": tuya::enum_(1), "high": tuya::enum_(2) } }],
        ]),
    ],
});
