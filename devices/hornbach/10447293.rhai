// HORNBACH 10447293 — 10445606 FLAIR Viyu Smart LED Ceiling Luminaire
// Port of the zigbee-herdsman-converters definition (src/devices/hornbach.ts, "10447293").

device(#{
    zigbee_model: ["VIYU_MUSICA_CCT_10447293"],
    model: "10447293",
    vendor: "HORNBACH",
    description: "10445606 FLAIR Viyu Smart LED Ceiling Luminaire",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] } }),
    ],
});
