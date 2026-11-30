// Philips 9290030517 — Hue white filament Edison ST64 E27 LED
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290030517").

device(#{
    zigbee_model: ["LWV005"],
    model: "9290030517",
    vendor: "Philips",
    description: "Hue white filament Edison ST64 E27 LED",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
