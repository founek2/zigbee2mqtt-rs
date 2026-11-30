// Tuya TS0601_temperature_humidity_sensor_3 — Temperature & humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_temperature_humidity_sensor_3").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_s1xgth2u" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_t3xd7l44" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_kdqrazmy" },
    ],
    model: "TS0601_temperature_humidity_sensor_3",
    vendor: "Tuya",
    description: "Temperature & humidity sensor",
    white_label: [
        #{ vendor: "Tuya", model: "TZE200_t3xd7l44", description: "Temperature and humidity sensor with clock", fingerprint: [#{ manufacturer_name: "_TZE200_t3xd7l44" }] },
    ],

    exposes: [
        e::temperature(),
        e::humidity(),
        e::battery(),
        e::enum_("temperature_unit", access::STATE_SET, ["celsius", "fahrenheit"]).with_description("Temperature unit"),
    ],

    extend: [
        tuya::base(#{ force_time_updates: true, query_on_configure: true, time_start: "1970" }),
        tuya::datapoints([
            [1, "temperature", "divideBy10"],
            [2, "humidity", "raw"],
            [4, "battery", "raw"],
            [9, "temperature_unit", "temperatureUnitEnum"],
            [19, "temperature_sensitivity", "raw"],
        ]),
    ],
});
