// Tuya TS0601_illuminance_temperature_humidity_sensor_2 — Illuminance sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_illuminance_temperature_humidity_sensor_2").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_rbbx5mfq" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_rbbx5mfq" },
    ],
    model: "TS0601_illuminance_temperature_humidity_sensor_2",
    vendor: "Tuya",
    description: "Illuminance sensor",

    exposes: [
        e::illuminance(),
        e::temperature(),
        e::humidity(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [2, "illuminance", "raw"],
            [6, "temperature", "divideBy10"],
            [7, "humidity", "divideBy10"],
        ]),
    ],
});
