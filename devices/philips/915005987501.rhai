// Philips 915005987501 — Hue Gradient Signe floor lamp (white)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "915005987501").

device(#{
    zigbee_model: ["915005987501"],
    model: "915005987501",
    vendor: "Philips",
    description: "Hue Gradient Signe floor lamp (white)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true, gradient: true }),
        identify(),
    ],
});
