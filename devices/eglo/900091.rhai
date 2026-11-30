// EGLO 900091 — ROVITO-Z ceiling light
// Port of the zigbee-herdsman-converters definition (src/devices/eglo.ts, "900091").

device(#{
    zigbee_model: ["EBF_RGB_Zm_CLP"],
    model: "900091",
    vendor: "EGLO",
    description: "ROVITO-Z ceiling light",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: true }),
    ],
});
