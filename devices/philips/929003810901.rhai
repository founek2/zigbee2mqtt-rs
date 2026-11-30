// Philips 929003810901 — Hue White Ambiance Milliskin GU10 spot
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003810901").

device(#{
    zigbee_model: ["929003810901_01", "929003810901_02", "929003810901_03"],
    model: "929003810901",
    vendor: "Philips",
    description: "Hue White Ambiance Milliskin GU10 spot",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
