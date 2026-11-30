// Philips 8719514279193 — Hue white filament Edison ST72 B22 LED
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8719514279193").

device(#{
    zigbee_model: ["LWV004"],
    model: "8719514279193",
    vendor: "Philips",
    description: "Hue white filament Edison ST72 B22 LED",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, effect: false, hue_effect: true }),
        identify(),
    ],
});
