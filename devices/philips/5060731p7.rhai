// Philips 5060731P7 — Hue White & Color ambience Centris ceiling light (4 spots)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "5060731P7").

device(#{
    zigbee_model: ["5060731P7_01", "5060731P7_02", "5060731P7_03", "5060731P7_04", "5060731P7_05"],
    model: "5060731P7",
    vendor: "Philips",
    description: "Hue White & Color ambience Centris ceiling light (4 spots)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
