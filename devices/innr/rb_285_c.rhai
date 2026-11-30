// Innr RB 285 C — E27 bulb RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RB 285 C").

device(#{
    zigbee_model: ["RB 285 C"],
    model: "RB 285 C",
    vendor: "Innr",
    description: "E27 bulb RGBW",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 555] }, color: #{ modes: ["xy", "hs"], enhanced_hue: false, apply_red_fix: true }, turns_off_at_brightness_1: true }),
    ],
});
