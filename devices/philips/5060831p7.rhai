// Philips 5060831P7 — Hue White & Color ambience Centris ceiling light (3 spots)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "5060831P7").

device(#{
    zigbee_model: ["5060831P7_01", "5060831P7_02", "5060831P7_03", "5060831P7_04"],
    model: "5060831P7",
    vendor: "Philips",
    description: "Hue White & Color ambience Centris ceiling light (3 spots)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
