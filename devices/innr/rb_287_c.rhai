// Innr RB 287 C — Smart Bulb Colour E27 1200lm
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RB 287 C").

device(#{
    zigbee_model: ["RB 287 C"],
    model: "RB 287 C",
    vendor: "Innr",
    description: "Smart Bulb Colour E27 1200lm",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 556] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, turns_off_at_brightness_1: true }),
    ],
});
