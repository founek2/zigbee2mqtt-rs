// Tuya RSH-HS06 — Temperature and humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "RSH-HS06").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ysm4dsb1" },
    ],
    model: "RSH-HS06",
    vendor: "Tuya",
    description: "Temperature and humidity sensor",

    exposes: [
        e::temperature(),
        e::humidity(),
        tuya::exposes::temperature_unit(),
        tuya::exposes::temperature_calibration(),
        tuya::exposes::humidity_calibration(),
        e::battery(),
    ],

    extend: [
        tuya::base(#{ query_on_device_announce: true, query_on_configure: true }),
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
