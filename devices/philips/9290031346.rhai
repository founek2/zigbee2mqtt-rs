// Philips 9290031346 — Hue white and color ambiance 5/6" retrofit recessed downlight
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290031346").

device(#{
    zigbee_model: ["LCD006"],
    model: "9290031346",
    vendor: "Philips",
    description: "Hue white and color ambiance 5/6\" retrofit recessed downlight",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
