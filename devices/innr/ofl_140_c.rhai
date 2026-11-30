// Innr OFL 140 C — Outdoor flex light colour LED strip 4m, 1000lm, RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "OFL 140 C").

device(#{
    zigbee_model: ["OFL 140 C"],
    model: "OFL 140 C",
    vendor: "Innr",
    description: "Outdoor flex light colour LED strip 4m, 1000lm, RGBW",
    ota: true,

    extend: [
        light(#{ color_temp: #{  }, color: #{ modes: ["xy", "hs"], apply_red_fix: true }, turns_off_at_brightness_1: true }),
    ],
});
