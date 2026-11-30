// Philips 915005732902 — Hue Fuzo outdoor wall light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "915005732902").

device(#{
    zigbee_model: ["PWM003"],
    model: "915005732902",
    vendor: "Philips",
    description: "Hue Fuzo outdoor wall light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
