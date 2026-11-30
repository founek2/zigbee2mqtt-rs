// HORNBACH 10011724 — FLAIR Viyu smart GU10 CCT lamp
// Port of the zigbee-herdsman-converters definition (src/devices/hornbach.ts, "10011724").

device(#{
    zigbee_model: ["VIYU-GU10-350-CCT-10011724"],
    model: "10011724",
    vendor: "HORNBACH",
    description: "FLAIR Viyu smart GU10 CCT lamp",

    extend: [
        light(#{ color_temp: #{  } }),
    ],
});
