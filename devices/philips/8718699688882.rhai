// Philips 8718699688882 — Hue white Filament bulb G93 E27 bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8718699688882").

device(#{
    zigbee_model: ["LWO001"],
    model: "8718699688882",
    vendor: "Philips",
    description: "Hue white Filament bulb G93 E27 bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
