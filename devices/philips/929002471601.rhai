// Philips 929002471601 — Hue white and color ambiance E26/E27 1600lm
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929002471601").

device(#{
    zigbee_model: ["LCA008"],
    model: "929002471601",
    vendor: "Philips",
    description: "Hue white and color ambiance E26/E27 1600lm",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
