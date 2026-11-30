// Philips 929002994901 — Hue gradient lightstrip
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929002994901").

device(#{
    zigbee_model: ["LCX004"],
    model: "929002994901",
    vendor: "Philips",
    description: "Hue gradient lightstrip",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true, gradient: true }),
        identify(),
    ],
});
