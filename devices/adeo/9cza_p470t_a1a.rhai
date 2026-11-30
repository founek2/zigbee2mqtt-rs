// ADEO 9CZA-P470T-A1A — ENKI LEXMAN E14 LED RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "9CZA-P470T-A1A").

device(#{
    zigbee_model: ["LXEK-3"],
    model: "9CZA-P470T-A1A",
    vendor: "ADEO",
    description: "ENKI LEXMAN E14 LED RGBW",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: true, turns_off_at_brightness_1: true }),
    ],
});
