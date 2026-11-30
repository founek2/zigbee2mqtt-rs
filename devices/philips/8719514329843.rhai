// Philips 8719514329843 — Hue A60 - E27 smart bulb - 800 lumen
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8719514329843").

device(#{
    zigbee_model: ["LWF004"],
    model: "8719514329843",
    vendor: "Philips",
    description: "Hue A60 - E27 smart bulb - 800 lumen",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
