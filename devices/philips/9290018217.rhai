// Philips 9290018217 — Hue white A60 bulb B22 bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290018217").

device(#{
    zigbee_model: ["LWA012"],
    model: "9290018217",
    vendor: "Philips",
    description: "Hue white A60 bulb B22 bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
