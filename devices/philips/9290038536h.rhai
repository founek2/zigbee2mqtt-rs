// Philips 9290038536H — Hue white ambiance and color
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290038536H").

device(#{
    zigbee_model: ["LCA012"],
    model: "9290038536H",
    vendor: "Philips",
    description: "Hue white ambiance and color",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [154, 455] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
