// Philips 929003621101 — Hue White & Color ambience Centris ceiling light (4 spots)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003621101").

device(#{
    zigbee_model: ["929003621101_01", "929003621101_02", "929003621101_03", "929003621101_04", "929003621101_05"],
    model: "929003621101",
    vendor: "Philips",
    description: "Hue White & Color ambience Centris ceiling light (4 spots)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
