// ADEO IA-CDZFB2AA007NA-MZN-01 — ENKI LEXMAN E27 LED white
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "IA-CDZFB2AA007NA-MZN-01").

device(#{
    zigbee_model: ["ZBEK-12"],
    model: "IA-CDZFB2AA007NA-MZN-01",
    vendor: "ADEO",
    description: "ENKI LEXMAN E27 LED white",

    extend: [
        light(#{ color_temp: #{ range: [153, 454] }, turns_off_at_brightness_1: true }),
    ],
});
