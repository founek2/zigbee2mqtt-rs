// Excellux ZS-300TF — Soil fertility sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZS-300TF").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_hdml1aav" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_hdml1aav" },
    ],
    model: "ZS-300TF",
    vendor: "Excellux",
    description: "Soil fertility sensor",

    exposes: [
        e::enum_("water_warning", access::STATE, ["none", "alarm"]).with_description("Water shortage warning"),
        e::enum_("soil_fertility_warning", access::STATE, ["none", "low", "high"]).with_description("Soil fertility warning"),
        e::numeric("battery", access::STATE).with_unit("%").with_description("Battery percentage").with_value_min(1).with_value_max(100).with_value_step(1),
        e::numeric("soil_moisture", access::STATE).with_unit("%").with_description("Measured soil moisture value"),
        e::numeric("soil_fertility", access::STATE).with_unit("μS/cm").with_description("Soil fertility value,between 0-5000").with_value_min(0).with_value_max(5000),
        e::temperature(),
        e::humidity(),
        e::illuminance(),
        e::numeric("report_period", access::STATE_SET).with_unit("S").with_description("sensor reporting period").with_value_min(5).with_value_max(1200).with_value_step(5),
        e::numeric("soil_calibration", access::STATE_SET).with_label("Soil moisture calibration").with_unit("%").with_description("Offset for measured soil moisture").with_value_min(-30).with_value_max(30).with_value_step(1),
        e::numeric("humidity_calibration", access::STATE_SET).with_unit("%").with_description("Humidity calibration").with_value_min(-30).with_value_max(30).with_value_step(1),
        e::numeric("illuminance_calibration", access::STATE_SET).with_unit("lux").with_description("Illuminance calibration").with_value_min(-15).with_value_max(1000).with_value_step(1),
        e::numeric("temperature_calibration", access::STATE_SET).with_unit("°C").with_description("Temperature calibration").with_value_min(-2).with_value_max(2).with_value_step(0.1),
        e::numeric("soil_warning", access::STATE_SET).with_unit("%").with_description("Soil water shortage humidity value").with_value_min(0).with_value_max(100).with_value_step(1),
        e::numeric("soil_fertility_calibration", access::STATE_SET).with_unit("μS/cm").with_description("Soil Fertility Calibration").with_value_min(-1000).with_value_max(1000).with_value_step(5),
        e::numeric("soil_fertility_set_v0", access::STATE_SET).with_unit("μS/cm").with_description("When the soil fertility value is lower than what threshold should a warning be issued").with_value_min(0).with_value_max(5000).with_value_step(1),
        e::numeric("soil_fertility_set_v1", access::STATE_SET).with_unit("μS/cm").with_description("When the soil fertility value is lower than what threshold should a warning be issued").with_value_min(0).with_value_max(5000).with_value_step(1),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [3, "soil_moisture", "raw"],
            [5, "temperature", "divideBy10"],
            [15, "battery", "raw"],
            [101, "humidity", "raw"],
            [102, "illuminance", "raw"],
            [103, "report_period", "raw"],
            [104, "soil_calibration", "raw"],
            [105, "humidity_calibration", "raw"],
            [106, "illuminance_calibration", "raw"],
            [107, "temperature_calibration", "divideBy10"],
            [110, "soil_warning", "raw"],
            [111, "water_warning", #{ lookup: #{ "none": tuya::enum_(0), "alarm": tuya::enum_(1) } }],
            [112, "soil_fertility", "raw"],
            [113, "soil_fertility_calibration", "raw"],
            [114, "soil_fertility_set_v0", "raw"],
            [115, "soil_fertility_set_v1", "raw"],
            [116, "soil_fertility_warning", #{ lookup: #{ "none": tuya::enum_(0), "low": tuya::enum_(1), "high": tuya::enum_(2) } }],
        ]),
    ],
});
