// Innr FL 122 C — Flex light colour LED strip 2m, 1440lm, RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "FL 122 C").

device(#{
    zigbee_model: ["FL 122 C"],
    model: "FL 122 C",
    vendor: "Innr",
    description: "Flex light colour LED strip 2m, 1440lm, RGBW",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [100, 350] }, color: #{ modes: ["xy", "hs"], apply_red_fix: true }, turns_off_at_brightness_1: true }),
    ],
});
