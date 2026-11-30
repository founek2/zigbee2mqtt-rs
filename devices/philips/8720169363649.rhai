// Philips 8720169363649 — Hue White A60 E27 810lm
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8720169363649").

device(#{
    zigbee_model: ["LWA032"],
    model: "8720169363649",
    vendor: "Philips",
    description: "Hue White A60 E27 810lm",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
