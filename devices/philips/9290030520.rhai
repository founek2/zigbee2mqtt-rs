// Philips 9290030520 — Hue white filament globe G25
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290030520").

device(#{
    zigbee_model: ["LWO006"],
    model: "9290030520",
    vendor: "Philips",
    description: "Hue white filament globe G25",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
