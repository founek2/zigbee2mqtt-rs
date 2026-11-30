// Philips 9290030518 — Philips filament E26 bulb
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290030518").

device(#{
    zigbee_model: ["LWV006"],
    model: "9290030518",
    vendor: "Philips",
    description: "Philips filament E26 bulb",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
