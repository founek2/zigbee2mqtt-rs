// HOBEIAN ZG-303Z — Soil moisture sensor
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-303Z").

device(#{
    zigbee_model: ["HS303Z"],
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_wqashyqo" },
        #{ model_id: "TS0601", manufacturer_name: "_TZD200_7khnomgh" },
    ],
    model: "ZG-303Z",
    vendor: "HOBEIAN",
    description: "Soil moisture sensor",
    white_label: [
        #{ vendor: "HYSYIOT", model: "HS303Z", description: "Soil moisture sensor", fingerprint: [#{ manufacturer_name: "_TZD200_7khnomgh" }] },
    ],

    exposes: [
        e::enum_("water_warning", access::STATE, ["none", "alarm"]).with_description("Water shortage warning"),
        e::temperature(),
        e::humidity(),
        e::numeric("soil_moisture", access::STATE).with_unit("%").with_description("Measured soil moisture value"),
        tuya::exposes::temperature_unit(),
        tuya::exposes::temperature_calibration(),
        tuya::exposes::humidity_calibration(),
        tuya::exposes::soil_calibration(),
        tuya::exposes::temperature_sampling(),
        tuya::exposes::soil_sampling(),
        tuya::exposes::soil_warning(),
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
