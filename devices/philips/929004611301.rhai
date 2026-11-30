// Philips 929004611301 — Hue Xamento White and Color Ambiance GU10 (white)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929004611301").

device(#{
    zigbee_model: ["929004611301_01", "929004611301_02", "929004611301_03"],
    model: "929004611301",
    vendor: "Philips",
    description: "Hue Xamento White and Color Ambiance GU10 (white)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
