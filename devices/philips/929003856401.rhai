// Philips 929003856401 — Hue White 75W A19- E26 smart bulb (1100lm)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003856401").

device(#{
    zigbee_model: ["LWA036"],
    model: "929003856401",
    vendor: "Philips",
    description: "Hue White 75W A19- E26 smart bulb (1100lm)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
