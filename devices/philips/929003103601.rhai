// Philips 929003103601 — Hue Signe floor lamp
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003103601").

device(#{
    zigbee_model: ["929003103601"],
    model: "929003103601",
    vendor: "Philips",
    description: "Hue Signe floor lamp",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
