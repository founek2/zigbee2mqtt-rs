// Philips 9290018216A — Hue white A60 bulb E27 806lm bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290018216A").

device(#{
    zigbee_model: ["LWA024"],
    model: "9290018216A",
    vendor: "Philips",
    description: "Hue white A60 bulb E27 806lm bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
