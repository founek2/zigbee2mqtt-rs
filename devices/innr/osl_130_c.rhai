// Innr OSL 130 C — Outdoor smart spot colour, 230lm/spot, RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "OSL 130 C").

device(#{
    zigbee_model: ["OSL 130 C"],
    model: "OSL 130 C",
    vendor: "Innr",
    description: "Outdoor smart spot colour, 230lm/spot, RGBW",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 555] }, color: #{ modes: ["xy", "hs"], apply_red_fix: true }, turns_off_at_brightness_1: true }),
    ],
});
