// Innr OFL 120 C — Outdoor flex light colour LED strip 2m, 550lm, RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "OFL 120 C").

device(#{
    zigbee_model: ["OFL 120 C"],
    model: "OFL 120 C",
    vendor: "Innr",
    description: "Outdoor flex light colour LED strip 2m, 550lm, RGBW",
    ota: true,

    extend: [
        light(#{ color_temp: #{  }, color: #{ modes: ["xy", "hs"], apply_red_fix: true }, turns_off_at_brightness_1: true }),
    ],
});
