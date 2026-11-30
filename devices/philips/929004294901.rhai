// Philips 929004294901 — Hue Essential lightstrip (5m)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929004294901").

device(#{
    zigbee_model: ["929004294901"],
    model: "929004294901",
    vendor: "Philips",
    description: "Hue Essential lightstrip (5m)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 447] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
