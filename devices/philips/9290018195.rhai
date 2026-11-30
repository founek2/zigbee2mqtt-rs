// Philips 9290018195 — Hue white GU10
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290018195").

device(#{
    zigbee_model: ["LWG001"],
    model: "9290018195",
    vendor: "Philips",
    description: "Hue white GU10",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
