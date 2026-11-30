// Philips 929002469202 — Hue white A60 bulb E27 1050lm with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929002469202").

device(#{
    zigbee_model: ["LWA017"],
    model: "929002469202",
    vendor: "Philips",
    description: "Hue white A60 bulb E27 1050lm with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
