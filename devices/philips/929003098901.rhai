// Philips 929003098901 — Hue White Inara outdoor light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003098901").

device(#{
    zigbee_model: ["929003098901"],
    model: "929003098901",
    vendor: "Philips",
    description: "Hue White Inara outdoor light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
