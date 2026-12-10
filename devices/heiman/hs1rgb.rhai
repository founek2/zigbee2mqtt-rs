// Heiman HS1RGB — Bulb E26/E27, RGB+WW 2700K, globe, opal, 400lm
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS1RGB").

device(#{
    zigbee_model: ["ColorLight"],
    model: "HS1RGB",
    vendor: "Heiman",
    description: "Bulb E26/E27, RGB+WW 2700K, globe, opal, 400lm",

    extend: [
        light(#{ color_temp: #{ range: [275, 295] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true, apply_red_fix: true }, turns_off_at_brightness1: true }),
    ],
});
