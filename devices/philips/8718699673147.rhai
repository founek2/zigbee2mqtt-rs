// Philips 8718699673147 — Hue white A60 bulb E27 bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8718699673147").

device(#{
    zigbee_model: ["LWA001"],
    model: "8718699673147",
    vendor: "Philips",
    description: "Hue white A60 bulb E27 bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
