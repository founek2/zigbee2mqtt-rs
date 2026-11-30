// Philips 8718696153062 — Hue Muscari floor light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8718696153062").

device(#{
    zigbee_model: ["LDD002"],
    model: "8718696153062",
    vendor: "Philips",
    description: "Hue Muscari floor light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
