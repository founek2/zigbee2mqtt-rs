// ADEO IG-CDZFB2G009RA-MZN-02 — ENKI LEXMAN E27 LED white filament 1055 lumen
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "IG-CDZFB2G009RA-MZN-02").

device(#{
    zigbee_model: ["ZBEK-8"],
    model: "IG-CDZFB2G009RA-MZN-02",
    vendor: "ADEO",
    description: "ENKI LEXMAN E27 LED white filament 1055 lumen",

    extend: [
        light(#{ color_temp: #{ range: [153, 454] }, turns_off_at_brightness_1: true }),
    ],
});
