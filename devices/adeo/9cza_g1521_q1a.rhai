// ADEO 9CZA-G1521-Q1A — ENKI LEXMAN E27 14W to 100W LED RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "9CZA-G1521-Q1A").

device(#{
    zigbee_model: ["LXEK-2"],
    model: "9CZA-G1521-Q1A",
    vendor: "ADEO",
    description: "ENKI LEXMAN E27 14W to 100W LED RGBW",

    extend: [
        light(#{ color_temp: #{  }, color: true, turns_off_at_brightness_1: true }),
    ],
});
