// HORNBACH 10454467 — FLAIR Viyu smart LED candle RGB E14
// Port of the zigbee-herdsman-converters definition (src/devices/hornbach.ts, "10454467").

device(#{
    zigbee_model: ["VIYU_C35_470_RGBW_10454467"],
    model: "10454467",
    vendor: "HORNBACH",
    description: "FLAIR Viyu smart LED candle RGB E14",

    extend: [
        light(#{ color_temp: #{ range: [153, 555] }, color: true }),
    ],
});
