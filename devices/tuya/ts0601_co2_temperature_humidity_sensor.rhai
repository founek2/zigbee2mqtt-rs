// Tuya TS0601_co2_temperature_humidity_sensor — CO2/temperature/humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_co2_temperature_humidity_sensor").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_pkpfn9hc" },
    ],
    model: "TS0601_co2_temperature_humidity_sensor",
    vendor: "Tuya",
    description: "CO2/temperature/humidity sensor",

    exposes: [
        e::co2(),
        e::temperature(),
        e::humidity(),
    ],

    extend: [
        tuya::base(#{ query_on_configure: true, query_on_device_announce: true }),
        tuya::datapoints([
            [2, "co2", "raw"],
            [18, "temperature", "divideBy10"],
            [19, "humidity", "raw"],
        ]),
    ],
});
