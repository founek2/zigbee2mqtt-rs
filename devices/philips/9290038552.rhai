// Philips 9290038552 — Hue White Ambiance 1100 lm A19 E26
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290038552").

device(#{
    zigbee_model: ["LTA018"],
    model: "9290038552",
    vendor: "Philips",
    description: "Hue White Ambiance 1100 lm A19 E26",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [50, 1000] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
