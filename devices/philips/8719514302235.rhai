// Philips 8719514302235 — Hue White Filament Bulb E14
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8719514302235").

device(#{
    zigbee_model: ["LWE004"],
    model: "8719514302235",
    vendor: "Philips",
    description: "Hue White Filament Bulb E14",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
