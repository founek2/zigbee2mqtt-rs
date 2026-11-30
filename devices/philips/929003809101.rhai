// Philips 929003809101 — Hue White & Color ambience Centris V2 ceiling light (3 spots)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003809101").

device(#{
    zigbee_model: ["929003809101_01", "929003809101_02", "929003809101_03", "929003809101_04"],
    model: "929003809101",
    vendor: "Philips",
    description: "Hue White & Color ambience Centris V2 ceiling light (3 spots)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
