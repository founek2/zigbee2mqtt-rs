// Philips 9290030519 — Hue white G93 E27 filament globe
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290030519").

device(#{
    zigbee_model: ["LWO005"],
    model: "9290030519",
    vendor: "Philips",
    description: "Hue white G93 E27 filament globe",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
