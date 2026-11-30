// Philips 929002422901 — Hue Play gradient lightstrip 75
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929002422901").

device(#{
    zigbee_model: ["LCX003"],
    model: "929002422901",
    vendor: "Philips",
    description: "Hue Play gradient lightstrip 75",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true, gradient: true }),
        identify(),
    ],
});
