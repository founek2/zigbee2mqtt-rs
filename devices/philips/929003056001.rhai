// Philips 929003056001 — Hue white ambiance Adore bathroom mirror light with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003056001").

device(#{
    zigbee_model: ["929003056001"],
    model: "929003056001",
    vendor: "Philips",
    description: "Hue white ambiance Adore bathroom mirror light with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
