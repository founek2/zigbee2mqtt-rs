// Philips 9290022415 — Hue White G25 E26 Edison Filament Globe Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290022415").

device(#{
    zigbee_model: ["LWO002"],
    model: "9290022415",
    vendor: "Philips",
    description: "Hue White G25 E26 Edison Filament Globe Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
