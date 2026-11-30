// Philips 929002469216 — Hue white E27 1100lm with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929002469216").

device(#{
    zigbee_model: ["8719514288232"],
    model: "929002469216",
    vendor: "Philips",
    description: "Hue white E27 1100lm with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
