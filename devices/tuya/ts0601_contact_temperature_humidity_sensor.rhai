// Tuya TS0601_contact_temperature_humidity_sensor — Contact, temperature and humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_contact_temperature_humidity_sensor").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_nvups4nh" },
    ],
    model: "TS0601_contact_temperature_humidity_sensor",
    vendor: "Tuya",
    description: "Contact, temperature and humidity sensor",
    white_label: [
        #{ vendor: "Aubess", model: "1005005194831629", description: "Contact, temperature and humidity sensor", fingerprint: [#{ manufacturer_name: "_TZE200_nvups4nh" }] },
    ],

    exposes: [
        e::contact(),
        e::temperature(),
        e::humidity(),
        e::battery(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "contact", "trueFalseInvert"],
            [2, "battery", "raw"],
            [7, "temperature", "divideBy10"],
            [8, "humidity", "raw"],
        ]),
    ],
});
