// AVATTO ZWSH16 — Smart temperature and humidity detector
// Port of the zigbee-herdsman-converters definition (src/devices/avatto.ts, "ZWSH16").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_s139roas" },
    ],
    model: "ZWSH16",
    vendor: "AVATTO",
    description: "Smart temperature and humidity detector",

    exposes: [
        e::battery(),
        e::temperature(),
        e::humidity(),
        e::enum_("temperature_unit", access::STATE_SET, ["celsius", "fahrenheit"]).with_description("Temperature unit"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "temperature", "divideBy10"],
            [2, "humidity", "raw"],
            [4, "battery", "raw"],
            [9, "temperature_unit", "temperatureUnit"],
        ]),
    ],
});
