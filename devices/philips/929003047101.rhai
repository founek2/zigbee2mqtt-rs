// Philips 929003047101 — Hue White ambiance Milliskin (round)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003047101").

device(#{
    zigbee_model: ["929003047101", "929003045101_03", "929003045101_01", "929003045101_02", "929003811101_01", "929003811101_02", "929003811101_03", "929003811001"],
    model: "929003047101",
    vendor: "Philips",
    description: "Hue White ambiance Milliskin (round)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
