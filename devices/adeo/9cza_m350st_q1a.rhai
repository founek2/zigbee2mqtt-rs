// ADEO 9CZA-M350ST-Q1A — ENKI LEXMAN GU-10 LED RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "9CZA-M350ST-Q1A").

device(#{
    zigbee_model: ["LXEK-4"],
    model: "9CZA-M350ST-Q1A",
    vendor: "ADEO",
    description: "ENKI LEXMAN GU-10 LED RGBW",

    extend: [
        light(#{ color_temp: #{  }, color: true, turns_off_at_brightness_1: true }),
    ],
});
