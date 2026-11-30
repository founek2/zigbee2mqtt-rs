// Philips 9290020399 — Hue white E14
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290020399").

device(#{
    zigbee_model: ["LWE002"],
    model: "9290020399",
    vendor: "Philips",
    description: "Hue white E14",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
