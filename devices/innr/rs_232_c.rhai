// Innr RS 232 C — GU10 spot, dimmable, RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RS 232 C").

device(#{
    zigbee_model: ["RS 232 C"],
    model: "RS 232 C",
    vendor: "Innr",
    description: "GU10 spot, dimmable, RGBW",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 555] }, color: #{ modes: ["xy", "hs"], enhanced_hue: false, apply_red_fix: true }, turns_off_at_brightness_1: true }),
    ],
});
