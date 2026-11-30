// Innr FL 230 C — Lightstrip colour, 3m
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "FL 230 C").

device(#{
    zigbee_model: ["FL 230 C"],
    model: "FL 230 C",
    vendor: "Innr",
    description: "Lightstrip colour, 3m",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [50, 1000] }, color: #{ modes: ["xy", "hs"], apply_red_fix: true }, turns_off_at_brightness_1: true }),
    ],
});
