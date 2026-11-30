// Philips 929003667001 — Hue white GU10 bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003667001").

device(#{
    zigbee_model: ["LWG006"],
    model: "929003667001",
    vendor: "Philips",
    description: "Hue white GU10 bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
