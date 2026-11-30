// Innr BY 185 C — B22 bulb RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "BY 185 C").

device(#{
    zigbee_model: ["BY 185 C"],
    model: "BY 185 C",
    vendor: "Innr",
    description: "B22 bulb RGBW",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 555] }, color: #{ modes: ["xy", "hs"], apply_red_fix: true }, turns_off_at_brightness_1: true }),
    ],
});
