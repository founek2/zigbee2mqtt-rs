// HORNBACH 10454470 — FLAIR Viyu smart GU10 CCT lamp
// Port of the zigbee-herdsman-converters definition (src/devices/hornbach.ts, "10454470").

device(#{
    zigbee_model: ["VIYU_GU10_350_CCT_10454470"],
    model: "10454470",
    vendor: "HORNBACH",
    description: "FLAIR Viyu smart GU10 CCT lamp",

    extend: [
        light(#{ color_temp: #{ range: [200, 454] } }),
    ],
});
