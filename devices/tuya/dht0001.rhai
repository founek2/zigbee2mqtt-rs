// Excellux DHT0001 — Temperature and humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "DHT0001").

device(#{
    fingerprint: [
        #{ model_id: "Excellux", manufacturer_name: "DHT0001" },
        #{ model_id: "Excellux", manufacturer_name: "DHTA001" },
    ],
    model: "DHT0001",
    vendor: "Excellux",
    description: "Temperature and humidity sensor",
    white_label: [
        #{ vendor: "Excellux", model: "DHTA001", fingerprint: [#{ model_id: "Excellux", manufacturer_name: "DHTA001" }] },
    ],

    exposes: [
        e::enum_("temperature_warning", access::STATE, ["none", "low", "high"]).with_description("Temperature warning. Low: temperature is lower than v0 and v1. High: temperature is higher than v0 and v1"),
        e::enum_("humidity_warning", access::STATE, ["none", "low", "high"]).with_description("Humidity warning. Low: humidity is lower than v0 and v1. High: humidity is higher than v0 and v1"),
        e::battery(),
        e::temperature(),
        e::humidity(),
        e::numeric("sampling_interval", access::STATE_SET).with_unit("s").with_description("Sampling interval").with_value_min(5).with_value_max(1200).with_value_step(5),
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
            [4, "battery", "raw"],
            [5, "temperature", "divideBy100"],
            [101, "sampling_interval", "raw"],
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
