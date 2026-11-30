// Philips 5042148P9 — Hue White ambiance Milliskin (square)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "5042148P9").

device(#{
    zigbee_model: ["5042148P9"],
    model: "5042148P9",
    vendor: "Philips",
    description: "Hue White ambiance Milliskin (square)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
