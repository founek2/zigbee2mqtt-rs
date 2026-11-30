// Philips 8719514328242 — Hue white ambiance E27 800lm with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8719514328242").

device(#{
    zigbee_model: ["LTA004"],
    model: "8719514328242",
    vendor: "Philips",
    description: "Hue white ambiance E27 800lm with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
