// Philips 929003597901 — Hue white ambiance Aurelle round panel light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003597901").

device(#{
    zigbee_model: ["929003597901"],
    model: "929003597901",
    vendor: "Philips",
    description: "Hue white ambiance Aurelle round panel light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
