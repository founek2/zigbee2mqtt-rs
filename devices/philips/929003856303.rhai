// Philips 929003856303 — Hue White A19 bulb E26 810lm with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003856303").

device(#{
    zigbee_model: ["LWA035"],
    model: "929003856303",
    vendor: "Philips",
    description: "Hue White A19 bulb E26 810lm with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
