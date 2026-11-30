// Philips 929002039801 — Hue white E12 with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929002039801").

device(#{
    zigbee_model: ["LWE001"],
    model: "929002039801",
    vendor: "Philips",
    description: "Hue white E12 with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
