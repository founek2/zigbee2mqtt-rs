// Philips 929003666501 — Hue White and color ambiance GU10 spot LED with Bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003666501").

device(#{
    zigbee_model: ["LCG006"],
    model: "929003666501",
    vendor: "Philips",
    description: "Hue White and color ambiance GU10 spot LED with Bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
