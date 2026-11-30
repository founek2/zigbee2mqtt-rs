// ADEO IM-CDZDGAAA0005KA_MAN — ENKI LEXMAN RGBTW GU10 Bulb
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "IM-CDZDGAAA0005KA_MAN").

device(#{
    zigbee_model: ["ZBEK-4"],
    model: "IM-CDZDGAAA0005KA_MAN",
    vendor: "ADEO",
    description: "ENKI LEXMAN RGBTW GU10 Bulb",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: true, turns_off_at_brightness_1: true }),
    ],
});
