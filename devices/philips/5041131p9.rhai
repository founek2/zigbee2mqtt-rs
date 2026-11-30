// Philips 5041131P9 — Hue White ambiance Milliskin
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "5041131P9").

device(#{
    zigbee_model: ["5041131P9", "5041148P9", "929003047301"],
    model: "5041131P9",
    vendor: "Philips",
    description: "Hue White ambiance Milliskin",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, effect: false, hue_effect: true }),
        identify(),
    ],
});
