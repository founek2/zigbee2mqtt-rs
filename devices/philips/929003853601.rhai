// Philips 929003853601 — Hue white and color ambiance A67 1600lm E27
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003853601").

device(#{
    zigbee_model: ["LCA022"],
    model: "929003853601",
    vendor: "Philips",
    description: "Hue white and color ambiance A67 1600lm E27",

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [50, 1000] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
