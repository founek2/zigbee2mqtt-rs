// Philips 3417831P6 — Hue white ambiance Adore spotlight with Bluetooth (1 spot)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "3417831P6").

device(#{
    zigbee_model: ["3417831P6", "929003056101"],
    model: "3417831P6",
    vendor: "Philips",
    description: "Hue white ambiance Adore spotlight with Bluetooth (1 spot)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
