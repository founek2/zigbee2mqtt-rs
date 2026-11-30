// Philips 3418631P6 — Hue Adore bathroom mirror
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "3418631P6").

device(#{
    zigbee_model: ["3418631P6"],
    model: "3418631P6",
    vendor: "Philips",
    description: "Hue Adore bathroom mirror",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
