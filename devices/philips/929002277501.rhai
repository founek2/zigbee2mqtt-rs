// Philips 929002277501 — Hue white A19 bulb E26 with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929002277501").

device(#{
    zigbee_model: ["LWA007"],
    model: "929002277501",
    vendor: "Philips",
    description: "Hue white A19 bulb E26 with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
