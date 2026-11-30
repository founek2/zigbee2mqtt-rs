// Philips 9290024717 — Hue white and color ambiance E26/A19 1600lm
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290024717").

device(#{
    zigbee_model: ["LCA009"],
    model: "9290024717",
    vendor: "Philips",
    description: "Hue white and color ambiance E26/A19 1600lm",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
