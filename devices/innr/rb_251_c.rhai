// Innr RB 251 C — E14 bulb RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RB 251 C").

device(#{
    zigbee_model: ["RB 251 C"],
    model: "RB 251 C",
    vendor: "Innr",
    description: "E14 bulb RGBW",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 555] }, color: #{ modes: ["xy", "hs"], enhanced_hue: false, apply_red_fix: true }, turns_off_at_brightness_1: true }),
    ],
});
