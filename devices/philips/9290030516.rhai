// Philips 9290030516 — Hue filament standard A60/E27 Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290030516").

device(#{
    zigbee_model: ["LWA023"],
    model: "9290030516",
    vendor: "Philips",
    description: "Hue filament standard A60/E27 Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
