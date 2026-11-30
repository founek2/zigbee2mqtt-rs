// Philips 929003808401 — Hue White & Color ambience Centris ceiling light (2 spots)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003808401").

device(#{
    zigbee_model: ["929003808401_01", "929003808401_02", "929003808401_03"],
    model: "929003808401",
    vendor: "Philips",
    description: "Hue White & Color ambience Centris ceiling light (2 spots)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
