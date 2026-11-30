// ADEO IG-CDZOTAAG014RA-MAN — ENKI LEXMAN E27 14W to 100W LED RGBW v2
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "IG-CDZOTAAG014RA-MAN").

device(#{
    zigbee_model: ["ZBEK-2"],
    model: "IG-CDZOTAAG014RA-MAN",
    vendor: "ADEO",
    description: "ENKI LEXMAN E27 14W to 100W LED RGBW v2",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: true, turns_off_at_brightness_1: true }),
    ],
});
