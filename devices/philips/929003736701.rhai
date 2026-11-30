// Philips 929003736701 — Hue White and Color Ambiance Datura Ceiling Light Square
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003736701").

device(#{
    zigbee_model: ["929003736701_01", "929003736701_02"],
    model: "929003736701",
    vendor: "Philips",
    description: "Hue White and Color Ambiance Datura Ceiling Light Square",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
