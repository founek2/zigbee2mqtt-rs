// Innr BY 286 C — B22 bulb RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "BY 286 C").

device(#{
    zigbee_model: ["BY 286 C"],
    model: "BY 286 C",
    vendor: "Innr",
    description: "B22 bulb RGBW",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 555] }, color: #{ modes: ["xy", "hs"], apply_red_fix: true }, turns_off_at_brightness_1: true }),
    ],
});
