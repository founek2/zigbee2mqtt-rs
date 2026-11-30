// Philips 13190230 — Hue white dimmer 1-10V
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "13190230").

device(#{
    zigbee_model: ["MWM001"],
    model: "13190230",
    vendor: "Philips",
    description: "Hue white dimmer 1-10V",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
