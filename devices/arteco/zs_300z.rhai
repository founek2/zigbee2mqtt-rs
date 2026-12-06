// Arteco ZS-300Z — Soil moisture sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZS-300Z").

device(#{
    zigbee_model: ["ZS-304Z"],
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_k7p2q5d9" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_65gzcss7" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_0ints6wl" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_yzr43ayq" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_0ints6wl" },
    ],
    model: "ZS-300Z",
    vendor: "Arteco",
    description: "Soil moisture sensor",
    white_label: [
        #{ vendor: "Arteco", model: "ZS-302Z", description: "Soil moisture sensor", fingerprint: [#{ manufacturer_name: "_TZE284_65gzcss7" }] },
        #{ vendor: "Arteco", model: "ZS-304Z", fingerprint: [#{ manufacturer_name: "_TZE284_0ints6wl" }, #{ manufacturer_name: "_TZE284_yzr43ayq" }, #{ model_id: "ZS-304Z" }] },
    ],

    exposes: [
        e::numeric("soil_moisture", access::STATE).with_unit("%").with_description("Measured soil moisture value"),
        e::numeric("soil_calibration", access::STATE_SET).with_label("Soil moisture calibration").with_unit("%").with_description("Offset for measured soil moisture").with_value_min(-30).with_value_max(30).with_value_step(1),
        e::binary("soil_moisture_warning", access::STATE, true, false).with_description("True when soil moisture is below the configured warning threshold").with_category("diagnostic"),
        e::numeric("soil_moisture_warning_threshold", access::STATE_SET).with_unit("%").with_description("Soil moisture percentage below which the soil moisture warning activates").with_category("config").with_value_min(0).with_value_max(100).with_value_step(1),
        e::numeric("soil_sampling", access::STATE_SET).with_label("Soil sampling interval").with_unit("s").with_description("Time interval between soil samplings").with_value_min(5).with_value_max(3600).with_value_step(1),
        e::temperature(),
        e::numeric("temperature_calibration", access::STATE_SET).with_unit("°C").with_description("Temperature calibration").with_value_min(-2).with_value_max(2).with_value_step(0.1),
        e::humidity(),
        e::numeric("humidity_calibration", access::STATE_SET).with_unit("%").with_description("Humidity calibration").with_value_min(-30).with_value_max(30).with_value_step(1),
        e::illuminance(),
        e::numeric("illuminance_calibration", access::STATE_SET).with_unit("lx").with_description("Illuminance calibration").with_value_min(0).with_value_max(100).with_value_step(1),
        e::enum_("water_warning", access::STATE, ["none", "alarm"]).with_description("Water shortage warning").with_category("diagnostic"),
        e::enum_("battery_state", access::STATE, ["low", "middle", "high"]).with_description("low: 16.67%, middle:16.68-83.33%, high: 83.34-100%").with_category("diagnostic"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [3, "soil_moisture", "raw"],
            [5, "temperature", "divideBy10"],
            [14, "battery_state", #{ lookup: #{ "low": tuya::enum_(0), "middle": tuya::enum_(1), "high": tuya::enum_(2) } }],
            [101, "humidity", "raw"],
            [102, "illuminance", "raw"],
            [103, "soil_sampling", "raw"],
            [104, "soil_calibration", "twosComplement8Bit"],
            [105, "humidity_calibration", "twosComplement8Bit"],
            [106, "illuminance_calibration", "multiplyBy10"],
            [107, "temperature_calibration", "twosComplement8BitScaled10x"],
            [110, "soil_moisture_warning", #{ from: "raw" }],
            [110, "soil_moisture_warning_threshold", #{ to: "raw" }],
            [111, "water_warning", #{ lookup: #{ "none": tuya::enum_(0), "alarm": tuya::enum_(1) } }],
        ]),
    ],
});
