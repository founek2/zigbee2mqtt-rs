// Philips 3261331P6 — Hue white ambiance Still (white)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "3261331P6").

device(#{
    zigbee_model: ["3261331P6", "929003055301"],
    model: "3261331P6",
    vendor: "Philips",
    description: "Hue white ambiance Still (white)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
