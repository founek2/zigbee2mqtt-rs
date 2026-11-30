// Innr RS 230 C — GU10 spot 350 lm, dimmable, RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RS 230 C").

device(#{
    zigbee_model: ["RS 230 C"],
    model: "RS 230 C",
    vendor: "Innr",
    description: "GU10 spot 350 lm, dimmable, RGBW",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 555] }, color: #{ modes: ["xy", "hs"], enhanced_hue: false, apply_red_fix: true }, turns_off_at_brightness_1: true }),
    ],
});
