// Philips 929003021301 — Hue White E17 470 lumen
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003021301").

device(#{
    zigbee_model: ["LWE008"],
    model: "929003021301",
    vendor: "Philips",
    description: "Hue White E17 470 lumen",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
