// Tuya TS0601_temperature_humidity_sensor_4 — Temperature & humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_temperature_humidity_sensor_4").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_9ern5sfh" },
    ],
    model: "TS0601_temperature_humidity_sensor_4",
    vendor: "Tuya",
    description: "Temperature & humidity sensor",

    exposes: [
        e::temperature(),
        e::humidity(),
        e::battery(),
        e::enum_("temperature_unit", access::STATE_SET, ["celsius", "fahrenheit"]).with_description("Temperature unit"),
    ],

    extend: [
        tuya::base(#{ force_time_updates: true, query_on_configure: true }),
        tuya::datapoints([
            [1, "temperature", "divideBy10"],
            [2, "humidity", "divideBy10"],
            [4, "battery", "raw"],
            [9, "temperature_unit", "temperatureUnitEnum"],
            [19, "temperature_sensitivity", "raw"],
        ]),
    ],
});
