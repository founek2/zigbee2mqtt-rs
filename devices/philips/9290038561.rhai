// Philips 9290038561 — Hue White A60 E27 1100 lumen
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290038561").

device(#{
    zigbee_model: ["LWA033"],
    model: "9290038561",
    vendor: "Philips",
    description: "Hue White A60 E27 1100 lumen",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
