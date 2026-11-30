// Philips 9290024406 — Hue P45 light bulb
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290024406").

device(#{
    zigbee_model: ["LWU001"],
    model: "9290024406",
    vendor: "Philips",
    description: "Hue P45 light bulb",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
