// ADEO IG-CDZFB2AG010RA-MNZ — ENKI LEXMAN E27 LED white
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "IG-CDZFB2AG010RA-MNZ").

device(#{
    zigbee_model: ["ZBEK-13"],
    model: "IG-CDZFB2AG010RA-MNZ",
    vendor: "ADEO",
    description: "ENKI LEXMAN E27 LED white",

    extend: [
        light(#{ color_temp: #{ range: [153, 454] }, turns_off_at_brightness_1: true }),
    ],
});
