// Tuya TS0601_soil — Soil sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_soil").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_myd45weu" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ga1maeof" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_2se8efxh" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_myd45weu" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_myd45weu" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_oitavov2" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_2nhqasjh" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_2se8efxh" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_9cqcpkgb" },
    ],
    model: "TS0601_soil",
    vendor: "Tuya",
    description: "Soil sensor",
    ota: true,

    exposes: [
        e::temperature(),
        e::numeric("soil_moisture", access::STATE).with_unit("%").with_description("Measured soil moisture value"),
        e::enum_("temperature_unit", access::STATE_SET, ["celsius", "fahrenheit"]).with_description("Temperature unit"),
        e::battery(),
        e::enum_("battery_state", access::STATE, ["low", "medium", "high"]).with_description("State of the battery").with_category("diagnostic"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [3, "soil_moisture", "raw"],
            [5, "temperature", "raw"],
            [9, "temperature_unit", "temperatureUnit"],
            [14, "battery_state", "batteryState"],
            [15, "battery", "raw"],
        ]),
    ],
});
