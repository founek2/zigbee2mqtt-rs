// Philips 9290022268 — Hue White A19 bulb with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290022268").

device(#{
    zigbee_model: ["LWA003", "LWW002", "LWA025"],
    model: "9290022268",
    vendor: "Philips",
    description: "Hue White A19 bulb with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
