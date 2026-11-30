// Philips 9290030514 — Hue Filament Standard A60/E27 bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290030514").

device(#{
    zigbee_model: ["LWA021"],
    model: "9290030514",
    vendor: "Philips",
    description: "Hue Filament Standard A60/E27 bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
