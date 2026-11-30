// Philips 9290024896 — Hue white and color ambiance E27 800lm
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290024896").

device(#{
    zigbee_model: ["LCA004"],
    model: "9290024896",
    vendor: "Philips",
    description: "Hue white and color ambiance E27 800lm",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
