// Tuya TS0601_airbox — zigbee air quality sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_airbox").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_8b9zpaav" },
    ],
    model: "TS0601_airbox",
    vendor: "Tuya",
    description: "zigbee air quality sensor",

    exposes: [
        e::temperature(),
        e::humidity(),
        e::co2(),
        e::numeric("voc", access::STATE).with_label("VOC").with_unit("ppb").with_description("Measured VOC value"),
        e::numeric("formaldehyd", access::STATE).with_unit("µg/m³").with_description("The measured formaldehyd value"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [2, "co2", "raw"],
            [18, "temperature", "divideBy10"],
            [19, "humidity", "raw"],
            [21, "voc", "divideBy100"],
            [22, "formaldehyd", "divideBy100"],
        ]),
    ],
});
