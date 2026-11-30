// Philips 929003045301 — Hue White and Color Ambiance GU10 (Centura)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003045301").

device(#{
    zigbee_model: ["929003045301_01", "929003045301_02", "929003045301_03"],
    model: "929003045301",
    vendor: "Philips",
    description: "Hue White and Color Ambiance GU10 (Centura)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
