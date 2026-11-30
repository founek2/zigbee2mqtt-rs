// Philips 929003089301 — Hue White and Color Ambiance Lucca wall light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003089301").

device(#{
    zigbee_model: ["929003089301"],
    model: "929003089301",
    vendor: "Philips",
    description: "Hue White and Color Ambiance Lucca wall light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
