// Philips 929003856201 — Hue White E27 1600lm
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003856201").

device(#{
    zigbee_model: ["LWA034"],
    model: "929003856201",
    vendor: "Philips",
    description: "Hue White E27 1600lm",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
