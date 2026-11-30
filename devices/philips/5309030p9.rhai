// Philips 5309030P9 — Hue White ambiance Runner single spotlight
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "5309030P9").

device(#{
    zigbee_model: ["5309030P9", "5309031P9", "5309030P6", "5309031P6", "929003046101"],
    model: "5309030P9",
    vendor: "Philips",
    description: "Hue White ambiance Runner single spotlight",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
