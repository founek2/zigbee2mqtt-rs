// Philips 1740393P0 — Hue White Lucca
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "1740393P0").

device(#{
    zigbee_model: ["1740393P0"],
    model: "1740393P0",
    vendor: "Philips",
    description: "Hue White Lucca",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
