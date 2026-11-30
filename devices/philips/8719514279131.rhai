// Philips 8719514279131 — Hue white E27 LED bulb filament giant globe
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8719514279131").

device(#{
    zigbee_model: ["LWO003"],
    model: "8719514279131",
    vendor: "Philips",
    description: "Hue white E27 LED bulb filament giant globe",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
