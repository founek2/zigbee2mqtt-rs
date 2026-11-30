// Philips 929002459201 — Hue white filament Edison ST72 E27 LED
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929002459201").

device(#{
    zigbee_model: ["LWV003"],
    model: "929002459201",
    vendor: "Philips",
    description: "Hue white filament Edison ST72 E27 LED",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
