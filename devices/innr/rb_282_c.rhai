// Innr RB 282 C — E27 bulb RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "RB 282 C").

device(#{
    zigbee_model: ["RB 282 C"],
    model: "RB 282 C",
    vendor: "Innr",
    description: "E27 bulb RGBW",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 556] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, turns_off_at_brightness_1: true }),
    ],
});
