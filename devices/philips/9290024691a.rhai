// Philips 9290024691A — Hue white single filament bulb A19 E26 with Bluetooth (1100 Lumen)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290024691A").

device(#{
    zigbee_model: ["LWA029"],
    model: "9290024691A",
    vendor: "Philips",
    description: "Hue white single filament bulb A19 E26 with Bluetooth (1100 Lumen)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
