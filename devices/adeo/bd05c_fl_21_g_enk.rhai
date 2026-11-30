// ADEO BD05C-FL-21-G-ENK — ENKI LEXMAN RGBCCT lamp
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "BD05C-FL-21-G-ENK").

device(#{
    zigbee_model: ["ZBEK-22"],
    model: "BD05C-FL-21-G-ENK",
    vendor: "ADEO",
    description: "ENKI LEXMAN RGBCCT lamp",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: true, turns_off_at_brightness_1: true }),
    ],
});
