// Philips 929003597601 — Hue white ambiance Aurelle square panel light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003597601").

device(#{
    zigbee_model: ["929003597601"],
    model: "929003597601",
    vendor: "Philips",
    description: "Hue white ambiance Aurelle square panel light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
