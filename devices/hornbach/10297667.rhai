// HORNBACH 10297667 — FLAIR Viyu smart LED bulb RGB E14
// Port of the zigbee-herdsman-converters definition (src/devices/hornbach.ts, "10297667").

device(#{
    zigbee_model: ["VIYU_C35_470_RGBW_10297667"],
    model: "10297667",
    vendor: "HORNBACH",
    description: "FLAIR Viyu smart LED bulb RGB E14",

    extend: [
        light(#{ color_temp: #{  }, color: true }),
    ],
});
