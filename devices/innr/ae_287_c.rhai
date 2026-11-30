// Innr AE 287 C — E26 bulb 1100lm, RGBCW
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "AE 287 C").

device(#{
    zigbee_model: ["AE 287 C"],
    model: "AE 287 C",
    vendor: "Innr",
    description: "E26 bulb 1100lm, RGBCW",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 556] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, turns_off_at_brightness_1: true }),
    ],
});
