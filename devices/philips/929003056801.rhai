// Philips 929003056801 — Hue Adore white ambiance bathroom mirror
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003056801").

device(#{
    zigbee_model: ["929003056801"],
    model: "929003056801",
    vendor: "Philips",
    description: "Hue Adore white ambiance bathroom mirror",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
