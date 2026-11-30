// HORNBACH 10454466 — FLAIR Viyu smart LED GU10 RGBW lamp
// Port of the zigbee-herdsman-converters definition (src/devices/hornbach.ts, "10454466").

device(#{
    zigbee_model: ["VIYU_GU10_350_RGBW_10454466"],
    model: "10454466",
    vendor: "HORNBACH",
    description: "FLAIR Viyu smart LED GU10 RGBW lamp",

    extend: [
        light(#{ color_temp: #{ range: [153, 555] }, color: true }),
    ],
});
