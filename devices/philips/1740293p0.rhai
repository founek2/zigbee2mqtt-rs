// Philips 1740293P0 — Hue Lucca Pedestal
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "1740293P0").

device(#{
    zigbee_model: ["1740293P0"],
    model: "1740293P0",
    vendor: "Philips",
    description: "Hue Lucca Pedestal",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
