// Philips 8719514491229 — Hue White and Color Ambiance E14
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8719514491229").

device(#{
    zigbee_model: ["LCU001"],
    model: "8719514491229",
    vendor: "Philips",
    description: "Hue White and Color Ambiance E14",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
