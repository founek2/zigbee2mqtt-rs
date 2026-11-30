// Tuya PM2.5_airbox — PM2.5 air quality sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "PM2.5_airbox").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_it9utkro" },
    ],
    model: "PM2.5_airbox",
    vendor: "Tuya",
    description: "PM2.5 air quality sensor",

    exposes: [
        e::numeric("pm25", access::STATE).with_label("PM25").with_unit("µg/m³").with_description("Measured PM2.5 (particulate matter) concentration").with_value_min(0).with_value_max(999).with_value_step(1),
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
            [20, "co2", "raw"],
            [21, "voc", "divideBy100"],
            [22, "formaldehyd", "divideBy100"],
        ]),
    ],
});
