// Excellux ZG-105NTH — Temperature and humidity sensor with probe
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZG-105NTH").

device(#{
    fingerprint: [
        #{ model_id: "Excellux", manufacturer_name: "NTCHT01" },
        #{ model_id: "Excellux", manufacturer_name: "NTCHT02" },
        #{ model_id: "Excellux", manufacturer_name: "NTCHT03" },
    ],
    model: "ZG-105NTH",
    vendor: "Excellux",
    description: "Temperature and humidity sensor with probe",
    white_label: [
        #{ vendor: "Excellux", model: "ZG-106NTH", description: "Temperature and humidity sensor with probe", fingerprint: [#{ manufacturer_name: "NTCHT02" }] },
        #{ vendor: "Excellux", model: "EZ-L01NTH", description: "Probe Temperature && Temperature && Humidity with LCD", fingerprint: [#{ manufacturer_name: "NTCHT03" }] },
    ],

    exposes: [
        e::enum_("probe_temperature_warning", access::STATE, ["none", "low", "high"]).with_description("Probe temperature sensor warning. Low: temperature is lower than v0 and v1. High: temperature is higher than v0 and v1"),
        e::enum_("temperature_warning", access::STATE, ["none", "low", "high"]).with_description("Temperature warning. Low: temperature is lower than v0 and v1. High: temperature is higher than v0 and v1"),
        e::enum_("humidity_warning", access::STATE, ["none", "low", "high"]).with_description("Humidity warning. Low: humidity is lower than v0 and v1. High: humidity is higher than v0 and v1"),
        e::battery(),
        e::numeric("probe_temperature", access::STATE).with_unit("°C").with_description("Probe temperature sensor").with_value_min(-40).with_value_max(120).with_value_step(0.1),
        e::temperature(),
        e::humidity(),
        e::numeric("sampling_interval", access::STATE_SET).with_unit("s").with_description("Sampling interval").with_value_min(5).with_value_max(1200).with_value_step(5),
        e::numeric("probe_temperature_calibration", access::STATE_SET).with_unit("°C").with_description("Probe temperature sensor calibration").with_value_min(-2).with_value_max(2).with_value_step(0.1),
        e::numeric("probe_temperature_v0_set", access::STATE_SET).with_unit("°C").with_description("Probe temperature sensor v0 threshold setting").with_value_min(-40).with_value_max(125).with_value_step(0.1),
        e::numeric("probe_temperature_v1_set", access::STATE_SET).with_unit("°C").with_description("Probe temperature sensor v1 threshold setting").with_value_min(-40).with_value_max(125).with_value_step(0.1),
        e::numeric("temperature_calibration", access::STATE_SET).with_unit("°C").with_description("Temperature calibration").with_value_min(-2).with_value_max(2).with_value_step(0.01),
        e::numeric("temperature_v0_set", access::STATE_SET).with_unit("°C").with_description("Temperature v0 threshold setting").with_value_min(-40).with_value_max(85).with_value_step(0.01),
        e::numeric("temperature_v1_set", access::STATE_SET).with_unit("°C").with_description("Temperature v1 threshold setting").with_value_min(-40).with_value_max(85).with_value_step(0.01),
        e::numeric("humidity_calibration", access::STATE_SET).with_unit("%").with_description("Humidity calibration").with_value_min(-10).with_value_max(10).with_value_step(0.01),
        e::numeric("humidity_v0_set", access::STATE_SET).with_unit("%").with_description("Humidity v0 threshold setting").with_value_min(0).with_value_max(100).with_value_step(0.01),
        e::numeric("humidity_v1_set", access::STATE_SET).with_unit("%").with_description("Humidity v1 threshold setting").with_value_min(0).with_value_max(100).with_value_step(0.01),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "probe_temperature", "divideBy10"],
            [4, "battery", "raw"],
            [5, "temperature", "divideBy100"],
            [101, "sampling_interval", "raw"],
            [108, "probe_temperature_calibration", "divideBy10"],
            [109, "probe_temperature_v0_set", "divideBy10"],
            [110, "probe_temperature_v1_set", "divideBy10"],
            [112, "probe_temperature_warning", #{ lookup: #{ "none": tuya::enum_(0), "low": tuya::enum_(1), "high": tuya::enum_(2) } }],
            [114, "temperature_calibration", "divideBy100"],
            [115, "temperature_v0_set", "divideBy100"],
            [116, "temperature_v1_set", "divideBy100"],
            [117, "temperature_warning", #{ lookup: #{ "none": tuya::enum_(0), "low": tuya::enum_(1), "high": tuya::enum_(2) } }],
            [118, "humidity", "divideBy100"],
            [119, "humidity_calibration", "divideBy100"],
            [120, "humidity_v0_set", "divideBy100"],
            [121, "humidity_v1_set", "divideBy100"],
            [122, "humidity_warning", #{ lookup: #{ "none": tuya::enum_(0), "low": tuya::enum_(1), "high": tuya::enum_(2) } }],
        ]),
    ],
});
