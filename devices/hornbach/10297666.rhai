// HORNBACH 10297666 — FLAIR Viyu smart GU10 RGBW lamp
// Port of the zigbee-herdsman-converters definition (src/devices/hornbach.ts, "10297666").

device(#{
    zigbee_model: ["VIYU_GU10_350_RGBW_10297666"],
    model: "10297666",
    vendor: "HORNBACH",
    description: "FLAIR Viyu smart GU10 RGBW lamp",

    extend: [
        light(#{ color_temp: #{  }, color: true }),
    ],
});
