// Philips 929003575501 — Hue White and Color Ambiance GU5.3
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003575501").

device(#{
    zigbee_model: ["LCG005"],
    model: "929003575501",
    vendor: "Philips",
    description: "Hue White and Color Ambiance GU5.3",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
