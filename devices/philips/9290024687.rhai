// Philips 9290024687 — Hue White and Color Ambiance A19 1100 lumen
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290024687").

device(#{
    zigbee_model: ["LCA007"],
    model: "9290024687",
    vendor: "Philips",
    description: "Hue White and Color Ambiance A19 1100 lumen",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
