// Philips 9290035753 — Hue White and Color Ambiance GU5.3
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290035753").

device(#{
    zigbee_model: ["LCG003"],
    model: "9290035753",
    vendor: "Philips",
    description: "Hue White and Color Ambiance GU5.3",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
