// HOBEIAN ZG-303Z — Soil moisture sensor
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-303Z").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_wqashyqo" },
    ],
    model: "ZG-303Z",
    vendor: "HOBEIAN",
    description: "Soil moisture sensor",

    exposes: [
        e::enum_("water_warning", access::STATE, ["none", "alarm"]).with_description("Water shortage warning"),
        e::temperature(),
        e::humidity(),
        e::numeric("soil_moisture", access::STATE).with_unit("%").with_description("Measured soil moisture value"),
        e::enum_("temperature_unit", access::STATE_SET, ["celsius", "fahrenheit"]).with_description("Temperature unit"),
        e::numeric("temperature_calibration", access::STATE_SET).with_unit("°C").with_description("Temperature calibration").with_value_min(-2).with_value_max(2).with_value_step(0.1),
        e::numeric("humidity_calibration", access::STATE_SET).with_unit("%").with_description("Humidity calibration").with_value_min(-30).with_value_max(30).with_value_step(1),
        e::numeric("soil_calibration", access::STATE_SET).with_label("Soil moisture calibration").with_unit("%").with_description("Offset for measured soil moisture").with_value_min(-30).with_value_max(30).with_value_step(1),
        e::numeric("temperature_sampling", access::STATE_SET).with_unit("s").with_description("Air temperature and humidity sampling").with_value_min(5).with_value_max(3600).with_value_step(1),
        e::numeric("soil_sampling", access::STATE_SET).with_label("Soil sampling interval").with_unit("s").with_description("Time interval between soil samplings").with_value_min(5).with_value_max(3600).with_value_step(1),
        e::numeric("soil_warning", access::STATE_SET).with_unit("%").with_description("Soil water shortage humidity value").with_value_min(0).with_value_max(100).with_value_step(1),
        e::battery(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "water_warning", #{ lookup: #{ "none": tuya::enum_(0), "alarm": tuya::enum_(1) } }],
            [103, "temperature", "divideBy10"],
            [109, "humidity", "raw"],
            [107, "soil_moisture", "raw"],
            [108, "battery", "raw"],
            [106, "temperature_unit", "temperatureUnit"],
            [104, "temperature_calibration", "divideBy10"],
            [105, "humidity_calibration", "raw"],
            [102, "soil_calibration", "raw"],
            [111, "temperature_sampling", "raw"],
            [112, "soil_sampling", "raw"],
            [110, "soil_warning", "raw"],
        ]),
    ],
});
