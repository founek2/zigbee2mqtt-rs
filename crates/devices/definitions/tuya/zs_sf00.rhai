// Arteco ZS-SF00 — Soil fertility sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZS-SF00").

device(#{
    fingerprint: [
        #{ model_id: "Arteco", manufacturer_name: "A89G12C" },
    ],
    model: "ZS-SF00",
    vendor: "Arteco",
    description: "Soil fertility sensor",

    exposes: [
        e::enum_("water_warning", access::STATE, ["none", "alarm"]).with_description("Water shortage warning"),
        e::enum_("soil_fertility_warning", access::STATE, ["none", "alarm"]).with_description("Soil fertility warning"),
        e::battery(),
        e::numeric("soil_moisture", access::STATE).with_unit("%").with_description("Measured soil moisture value"),
        e::numeric("soil_fertility", access::STATE).with_unit("μS/cm").with_description("Soil fertility value,between 0-5000").with_value_min(0).with_value_max(5000),
        e::temperature(),
        e::humidity(),
        e::illuminance(),
        tuya::exposes::soil_sampling(),
        tuya::exposes::soil_calibration(),
        tuya::exposes::humidity_calibration(),
        e::numeric("illuminance_calibration", access::STATE_SET).with_unit("lux").with_description("Illuminance calibration").with_value_min(-15).with_value_max(1000).with_value_step(1),
        tuya::exposes::temperature_calibration(),
        tuya::exposes::soil_warning(),
        e::numeric("soil_fertility_warning_setting", access::STATE_SET).with_unit("μS/cm").with_description("When the soil fertility value is lower than what threshold should a warning be issued").with_value_min(100).with_value_max(5000).with_value_step(1),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [3, "soil_moisture", "raw"],
            [5, "temperature", "divideBy10"],
            [14, "battery", "raw"],
            [101, "humidity", "raw"],
            [102, "illuminance", "raw"],
            [103, "soil_sampling", "raw"],
            [104, "soil_calibration", "raw"],
            [105, "humidity_calibration", "raw"],
            [106, "illuminance_calibration", "raw"],
            [107, "temperature_calibration", "divideBy10"],
            [110, "soil_warning", "raw"],
            [111, "water_warning", #{ lookup: #{ "none": tuya::enum_(0), "alarm": tuya::enum_(1) } }],
            [112, "soil_fertility", "raw"],
            [114, "soil_fertility_warning_setting", "raw"],
            [115, "soil_fertility_warning", #{ lookup: #{ "none": tuya::enum_(0), "alarm": tuya::enum_(1) } }],
        ]),
    ],
});
