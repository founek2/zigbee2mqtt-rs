// Innr OFL 142 C — Outdoor flex light colour LED strip 4m, 1440lm, RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "OFL 142 C").

device(#{
    zigbee_model: ["OFL 142 C"],
    model: "OFL 142 C",
    vendor: "Innr",
    description: "Outdoor flex light colour LED strip 4m, 1440lm, RGBW",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [100, 350] }, color: #{ modes: ["xy", "hs"], apply_red_fix: true }, turns_off_at_brightness_1: true, power_on_behavior: false }),
    ],
});
