// Tuya ZG-227ZL — Temperature & humidity LCD sensor
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-227ZL").

device(#{
    zigbee_model: ["ZG-227Z", "ZG-227ZL", "AY201Z"],
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_qoy0ekbd" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_znbl8dj5" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_a8sdabtg" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_dikkika5" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_vs0skpuc" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_3xfjp0ag" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ehhrv2e3" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_lhqtjwax" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_y8wkaq6w" },
    ],
    model: "ZG-227ZL",
    vendor: "Tuya",
    description: "Temperature & humidity LCD sensor",
    white_label: [
        #{ vendor: "HOBEIAN", model: "ZG-227Z", description: "Temperature & humidity sensor", fingerprint: [#{ model_id: "ZG-227Z" }, #{ manufacturer_name: "_TZE200_a8sdabtg" }, #{ manufacturer_name: "_TZE200_vs0skpuc" }, #{ manufacturer_name: "_TZE200_ehhrv2e3" }, #{ manufacturer_name: "_TZE200_dikkika5" }, #{ manufacturer_name: "_TZE200_lhqtjwax" }, #{ manufacturer_name: "_TZE200_vs0skpuc" }] },
        #{ vendor: "KOJIMA", model: "KOJIMA-THS-ZG-LCD", description: "Temperature and humidity sensor", fingerprint: [#{ manufacturer_name: "_TZE200_dikkika5" }, #{ manufacturer_name: "_TZE200_y8wkaq6w" }] },
        #{ vendor: "AOYAN", model: "AY201Z", description: "Temperature & humidity LCD sensor", fingerprint: [#{ model_id: "AY201Z" }] },
    ],

    exposes: [
        e::temperature(),
        e::humidity(),
        e::enum_("temperature_unit", access::STATE_SET, ["celsius", "fahrenheit"]).with_description("Temperature unit"),
        e::numeric("temperature_calibration", access::STATE_SET).with_unit("°C").with_description("Temperature calibration").with_value_min(-2).with_value_max(2).with_value_step(0.1),
        e::numeric("humidity_calibration", access::STATE_SET).with_unit("%").with_description("Humidity calibration").with_value_min(-30).with_value_max(30).with_value_step(1),
        e::battery(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "temperature", "divideBy10"],
            [2, "humidity", "raw"],
            [4, "battery", "raw"],
            [9, "temperature_unit", "temperatureUnit"],
            [23, "temperature_calibration", "divideBy10"],
            [24, "humidity_calibration", "raw"],
        ]),
    ],
});
