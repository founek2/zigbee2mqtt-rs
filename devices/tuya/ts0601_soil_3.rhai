// Tuya TS0601_soil_3 — Soil sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_soil_3").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_aao3yzhs" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_nhgdf6qr" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_nhgdf6qr" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_ap9owrsa" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_33bwcga2" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_wckqztdq" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_3urschql" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_tgrzpqf4" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE2841000000_tgrzpqf4" },
    ],
    model: "TS0601_soil_3",
    vendor: "Tuya",
    description: "Soil sensor",
    white_label: [
        #{ vendor: "GIEX", model: "GX04", description: "Soil Moisture Sensor", fingerprint: [#{ manufacturer_name: "_TZE284_nhgdf6qr" }] },
        #{ vendor: "GIEX", model: "GX06", description: "Soil Moisture Sensor", fingerprint: [#{ manufacturer_name: "_TZE284_3urschql" }] },
    ],

    exposes: |device, options| {
        let exposes = [
            e::temperature(),
            e::numeric("soil_moisture", access::STATE).with_unit("%").with_description("Measured soil moisture value"),
        ];
        if device.manufacturer_name == "_TZE284_3urschql" {
            exposes += [
                e::enum_("brightness_level", access::STATE, ["lower", "low", "normal", "high", "higher"]).with_description("Brightness level"),
            ];
        }
        exposes += [
            e::enum_("temperature_unit", access::STATE_SET, ["celsius", "fahrenheit"]).with_description("Temperature unit"),
            e::battery(),
            e::enum_("battery_state", access::STATE, ["low", "medium", "high"]).with_description("State of the battery").with_category("diagnostic"),
        ];
        exposes
    },

    extend: [
        tuya::base(),
        tuya::datapoints([
            [2, "brightness_level", #{ lookup: #{ "lower": tuya::enum_(0), "low": tuya::enum_(1), "normal": tuya::enum_(2), "high": tuya::enum_(3), "higher": tuya::enum_(4) } }],
            [3, "soil_moisture", "raw"],
            [5, "temperature", "divideBy10"],
            [9, "temperature_unit", "temperatureUnit"],
            [14, "battery_state", "batteryState"],
            [15, "battery", "raw"],
        ]),
    ],
});
