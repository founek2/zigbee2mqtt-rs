// Philips 929002477901 — Hue white filament Edison ST72 E27 LED warm-to-cool
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929002477901").

device(#{
    zigbee_model: ["LTV002"],
    model: "929002477901",
    vendor: "Philips",
    description: "Hue white filament Edison ST72 E27 LED warm-to-cool",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [222, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
