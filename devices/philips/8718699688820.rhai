// Philips 8718699688820 — Hue Filament Standard A60/E27 bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8718699688820").

device(#{
    zigbee_model: ["LWA004"],
    model: "8718699688820",
    vendor: "Philips",
    description: "Hue Filament Standard A60/E27 bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
