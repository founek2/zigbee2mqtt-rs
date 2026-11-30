// Philips 929003054301 — Hue White Ambiance Cher Pendant
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003054301").

device(#{
    zigbee_model: ["929003054301"],
    model: "929003054301",
    vendor: "Philips",
    description: "Hue White Ambiance Cher Pendant",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
