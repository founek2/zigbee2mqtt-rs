// ADEO IP-CDZOTAAP005JA-MAN — ENKI LEXMAN E14 LED RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "IP-CDZOTAAP005JA-MAN").

device(#{
    zigbee_model: ["ZBEK-3"],
    model: "IP-CDZOTAAP005JA-MAN",
    vendor: "ADEO",
    description: "ENKI LEXMAN E14 LED RGBW",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: true, turns_off_at_brightness_1: true }),
    ],
});
