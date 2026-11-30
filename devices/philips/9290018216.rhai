// Philips 9290018216 — Hue white A60 bulb E27 bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290018216").

device(#{
    zigbee_model: ["LWW003", "LWF003", "1740547P0"],
    model: "9290018216",
    vendor: "Philips",
    description: "Hue white A60 bulb E27 bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
