// Philips 929002297503 — Hue White Ambiance E17 40W
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929002297503").

device(#{
    zigbee_model: ["929002297503"],
    model: "929002297503",
    vendor: "Philips",
    description: "Hue White Ambiance E17 40W",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
