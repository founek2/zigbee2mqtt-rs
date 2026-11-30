// Philips 929002471901 — Hue white ambiance E27 1600lm with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929002471901").

device(#{
    zigbee_model: ["LTA011"],
    model: "929002471901",
    vendor: "Philips",
    description: "Hue white ambiance E27 1600lm with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
