// ADEO 9CZA-A806ST-Q1Z — ENKI LEXMAN E27 LED white
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "9CZA-A806ST-Q1Z").

device(#{
    zigbee_model: ["LXEK-7"],
    model: "9CZA-A806ST-Q1Z",
    vendor: "ADEO",
    description: "ENKI LEXMAN E27 LED white",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, turns_off_at_brightness_1: true }),
    ],
});
