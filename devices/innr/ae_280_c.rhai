// Innr AE 280 C — E26 bulb RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "AE 280 C").

device(#{
    zigbee_model: ["AE 280 C"],
    model: "AE 280 C",
    vendor: "Innr",
    description: "E26 bulb RGBW",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [153, 555] }, color: #{ modes: ["xy", "hs"], apply_red_fix: true }, turns_off_at_brightness_1: true }),
    ],
});
