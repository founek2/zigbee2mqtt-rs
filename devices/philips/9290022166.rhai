// Philips 9290022166 — Hue white and color ambiance E26/E27
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290022166").

device(#{
    zigbee_model: ["LCA001", "LCA002", "LCA003"],
    model: "9290022166",
    vendor: "Philips",
    description: "Hue white and color ambiance E26/E27",
    ota: true,
    endpoints: #{ "default": 11 },

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
