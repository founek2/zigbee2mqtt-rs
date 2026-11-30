// Philips 929003479901 — Hue Gradient Signe floor lamp (oak)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003479901").

device(#{
    zigbee_model: ["929003479901"],
    model: "929003479901",
    vendor: "Philips",
    description: "Hue Gradient Signe floor lamp (oak)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true, gradient: true }),
        identify(),
    ],
});
