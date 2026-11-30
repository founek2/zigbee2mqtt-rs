// Philips 929003621301 — Hue White & Color ambience Centris ceiling light (4 spots) (black)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003621301").

device(#{
    zigbee_model: ["929003621301_01", "929003621301_02", "929003621301_03", "929003621301_04", "929003621301_05"],
    model: "929003621301",
    vendor: "Philips",
    description: "Hue White & Color ambience Centris ceiling light (4 spots) (black)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
