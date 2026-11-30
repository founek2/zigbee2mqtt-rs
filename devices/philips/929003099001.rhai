// Philips 929003099001 — Hue white ambiance Aurelle square panel light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003099001").

device(#{
    zigbee_model: ["929003099001", "929003099201", "929003099002", "929003099202"],
    model: "929003099001",
    vendor: "Philips",
    description: "Hue white ambiance Aurelle square panel light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
