// Philips 929002335001 — Hue white A21 bulb B22 with Bluetooth (1600 Lumen)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929002335001").

device(#{
    zigbee_model: ["LWA010"],
    model: "929002335001",
    vendor: "Philips",
    description: "Hue white A21 bulb B22 with Bluetooth (1600 Lumen)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
