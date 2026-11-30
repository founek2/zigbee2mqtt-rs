// Philips 9290022411 — Hue white single filament bulb A19 E26 with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290022411").

device(#{
    zigbee_model: ["LWA005"],
    model: "9290022411",
    vendor: "Philips",
    description: "Hue white single filament bulb A19 E26 with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
