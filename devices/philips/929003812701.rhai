// Philips 929003812701 — Hue Xamento White and Color Ambiance GU10 (Black)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003812701").

device(#{
    zigbee_model: ["929003812701_01", "929003812701_02", "929003812701_03"],
    model: "929003812701",
    vendor: "Philips",
    description: "Hue Xamento White and Color Ambiance GU10 (Black)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
