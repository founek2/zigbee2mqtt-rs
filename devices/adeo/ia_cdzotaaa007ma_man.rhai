// ADEO IA-CDZOTAAA007MA-MAN — ENKI LEXMAN E27 7.2 to 60W LED RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "IA-CDZOTAAA007MA-MAN").

device(#{
    zigbee_model: ["ZBEK-1"],
    model: "IA-CDZOTAAA007MA-MAN",
    vendor: "ADEO",
    description: "ENKI LEXMAN E27 7.2 to 60W LED RGBW",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: true, turns_off_at_brightness_1: true }),
    ],
});
