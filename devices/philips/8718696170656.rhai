// Philips 8718696170656 — Hue White Fuzo outdoor floor light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8718696170656").

device(#{
    zigbee_model: ["1744830P7"],
    model: "8718696170656",
    vendor: "Philips",
    description: "Hue White Fuzo outdoor floor light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
