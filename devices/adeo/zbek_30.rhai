// ADEO ZBEK-30 — ENKI LEXMAN Gdansk
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "ZBEK-30").

device(#{
    zigbee_model: ["ZBEK-30"],
    model: "ZBEK-30",
    vendor: "ADEO",
    description: "ENKI LEXMAN Gdansk",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, turns_off_at_brightness_1: true }),
    ],
});
