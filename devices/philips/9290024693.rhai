// Philips 9290024693 — Hue white A60 bulb B22 1055lm with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290024693").

device(#{
    zigbee_model: ["LWA018", "LWA028"],
    model: "9290024693",
    vendor: "Philips",
    description: "Hue white A60 bulb B22 1055lm with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
