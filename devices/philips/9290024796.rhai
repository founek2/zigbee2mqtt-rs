// Philips 9290024796 — Hue Filament White E12
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290024796").

device(#{
    zigbee_model: ["LWE005"],
    model: "9290024796",
    vendor: "Philips",
    description: "Hue Filament White E12",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
