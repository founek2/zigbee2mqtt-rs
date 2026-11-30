// Philips 929003074801 — Hue Xamento White and Color Ambiance GU10
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003074801").

device(#{
    zigbee_model: ["929003074801_01", "929003074801_02", "929003074801_03"],
    model: "929003074801",
    vendor: "Philips",
    description: "Hue Xamento White and Color Ambiance GU10",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
