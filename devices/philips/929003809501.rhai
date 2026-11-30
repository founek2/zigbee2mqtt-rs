// Philips 929003809501 — Hue White and Color Ambiance GU10 (Centura - Black)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003809501").

device(#{
    zigbee_model: ["929003809501_01", "929003809501_02", "929003809501_03"],
    model: "929003809501",
    vendor: "Philips",
    description: "Hue White and Color Ambiance GU10 (Centura - Black)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
