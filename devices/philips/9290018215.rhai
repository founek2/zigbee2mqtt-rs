// Philips 9290018215 — Hue white A19 bulb E26 bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290018215").

device(#{
    zigbee_model: ["LWA002"],
    model: "9290018215",
    vendor: "Philips",
    description: "Hue white A19 bulb E26 bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
