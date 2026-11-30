// Tuya TS0601_air_quality_sensor_2 — Air quality sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_air_quality_sensor_2").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_dak2k10o" },
    ],
    model: "TS0601_air_quality_sensor_2",
    vendor: "Tuya",
    description: "Air quality sensor",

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
            [19, "humidity", "divideBy10"],
            [21, "voc", "raw"],
            [22, "formaldehyd", "raw"],
        ]),
    ],
});
