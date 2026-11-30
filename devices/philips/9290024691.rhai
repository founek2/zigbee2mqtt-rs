// Philips 9290024691 — Hue white single filament bulb A19 E26 with Bluetooth (1100 Lumen)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290024691").

device(#{
    zigbee_model: ["LWA019"],
    model: "9290024691",
    vendor: "Philips",
    description: "Hue white single filament bulb A19 E26 with Bluetooth (1100 Lumen)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
