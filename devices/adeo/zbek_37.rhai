// ADEO ZBEK-37 — ENKI LEXMAN Vizzini ENKI D40
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "ZBEK-37").

device(#{
    zigbee_model: ["ZBEK-37"],
    model: "ZBEK-37",
    vendor: "ADEO",
    description: "ENKI LEXMAN Vizzini ENKI D40",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
    ],
});
