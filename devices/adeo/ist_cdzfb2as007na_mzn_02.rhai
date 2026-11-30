// ADEO IST-CDZFB2AS007NA-MZN-02 — ENKI LEXMAN E27 LED Edison white filament 806 lumen
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "IST-CDZFB2AS007NA-MZN-02").

device(#{
    zigbee_model: ["ZBEK-7"],
    model: "IST-CDZFB2AS007NA-MZN-02",
    vendor: "ADEO",
    description: "ENKI LEXMAN E27 LED Edison white filament 806 lumen",

    extend: [
        light(#{ color_temp: #{ range: [153, 454] }, turns_off_at_brightness_1: true }),
    ],
});
