// Philips 929003055501 — Hue white ambiance Still (black)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003055501").

device(#{
    zigbee_model: ["929003055501"],
    model: "929003055501",
    vendor: "Philips",
    description: "Hue white ambiance Still (black)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
