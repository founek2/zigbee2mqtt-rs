// Philips 929003055401 — Hue white ambiance Still (aluminium)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003055401").

device(#{
    zigbee_model: ["929003055401"],
    model: "929003055401",
    vendor: "Philips",
    description: "Hue white ambiance Still (aluminium)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
