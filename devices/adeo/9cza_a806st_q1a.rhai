// ADEO 9CZA-A806ST-Q1A — ENKI LEXMAN E27 LED RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "9CZA-A806ST-Q1A").

device(#{
    zigbee_model: ["LXEK-1"],
    model: "9CZA-A806ST-Q1A",
    vendor: "ADEO",
    description: "ENKI LEXMAN E27 LED RGBW",

    extend: [
        light(#{ color_temp: #{  }, color: true, turns_off_at_brightness_1: true }),
    ],
});
