// ADEO IG-CDZB2AG009RA-MZN-01 — ENKI LEXMAN E27 Led white bulb
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "IG-CDZB2AG009RA-MZN-01").

device(#{
    zigbee_model: ["ZBEK-6"],
    model: "IG-CDZB2AG009RA-MZN-01",
    vendor: "ADEO",
    description: "ENKI LEXMAN E27 Led white bulb",

    extend: [
        light(#{ color_temp: #{ range: [153, 454] }, turns_off_at_brightness_1: true }),
    ],
});
