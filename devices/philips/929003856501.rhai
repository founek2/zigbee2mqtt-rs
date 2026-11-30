// Philips 929003856501 — Hue white A21 bulb E26 with Bluetooth (1600 Lumen)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003856501").

device(#{
    zigbee_model: ["LWA037"],
    model: "929003856501",
    vendor: "Philips",
    description: "Hue white A21 bulb E26 with Bluetooth (1600 Lumen)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
