// Philips 929003047001 — Hue White ambiance Milliskin (round)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003047001").

device(#{
    zigbee_model: ["929003047001"],
    model: "929003047001",
    vendor: "Philips",
    description: "Hue White ambiance Milliskin (round)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
