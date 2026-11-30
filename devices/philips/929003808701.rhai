// Philips 929003808701 — Hue White & Color ambience Centris ceiling light (3 spots)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003808701").

device(#{
    zigbee_model: ["929003808701_01", "929003808701_02", "929003808701_03", "929003808701_04"],
    model: "929003808701",
    vendor: "Philips",
    description: "Hue White & Color ambience Centris ceiling light (3 spots)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
