// Philips 9290018609 — Hue White E26 806 lumen
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290018609").

device(#{
    zigbee_model: ["LWB016"],
    model: "9290018609",
    vendor: "Philips",
    description: "Hue White E26 806 lumen",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
