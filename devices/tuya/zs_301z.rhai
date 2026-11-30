// Arteco ZS-301Z — Soil moisture sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZS-301Z").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_o9ofysmo" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_xc3vwx5a" },
    ],
    model: "ZS-301Z",
    vendor: "Arteco",
    description: "Soil moisture sensor",

    exposes: [
        e::enum_("battery_state", access::STATE, ["low", "middle", "high"]).with_description("low: 1-25%, middle: 26-50%, high: 51-100%").with_category("diagnostic"),
        e::temperature(),
        e::numeric("soil_moisture", access::STATE).with_unit("%").with_description("Measured soil moisture value"),
        e::humidity(),
        e::illuminance(),
        e::numeric("humidity_calibration", access::STATE_SET).with_unit("%").with_description("Adjust humidity").with_value_min(-30).with_value_max(30).with_value_step(1),
        e::numeric("report_interval", access::STATE_SET).with_unit("s").with_description("Report interval").with_value_min(30).with_value_max(1200).with_value_step(30),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [3, "soil_moisture", "raw"],
            [5, "temperature", "divideBy10"],
            [14, "battery_state", #{ lookup: #{ "low": tuya::enum_(0), "middle": tuya::enum_(1), "high": tuya::enum_(2) } }],
            [101, "humidity", "raw"],
            [102, "illuminance", "raw"],
            [103, "humidity_calibration", "raw"],
            [104, "report_interval", "raw"],
        ]),
    ],
});
