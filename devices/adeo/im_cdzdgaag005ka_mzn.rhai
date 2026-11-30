// ADEO IM-CDZDGAAG005KA-MZN — ENKI LEXMAN GU-10 LED white
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "IM-CDZDGAAG005KA-MZN").

device(#{
    zigbee_model: ["ZBEK-11"],
    model: "IM-CDZDGAAG005KA-MZN",
    vendor: "ADEO",
    description: "ENKI LEXMAN GU-10 LED white",

    extend: [
        light(#{ color_temp: #{ range: [153, 454] }, turns_off_at_brightness_1: true }),
    ],
});
