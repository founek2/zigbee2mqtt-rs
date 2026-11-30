// Innr OGL 130 C — Outdoor smart globe lights
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "OGL 130 C").

device(#{
    zigbee_model: ["OGL 130 C"],
    model: "OGL 130 C",
    vendor: "Innr",
    description: "Outdoor smart globe lights",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [100, 1000] }, color: #{ modes: ["xy", "hs"], apply_red_fix: true }, turns_off_at_brightness_1: true, power_on_behavior: false }),
    ],
});
