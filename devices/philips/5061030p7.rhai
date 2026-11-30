// Philips 5061030P7 — Hue White & Color ambience Centris ceiling light (2 spots) (black)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "5061030P7").

device(#{
    zigbee_model: ["5061030P7_01", "5061030P7_02", "5061030P7_03"],
    model: "5061030P7",
    vendor: "Philips",
    description: "Hue White & Color ambience Centris ceiling light (2 spots) (black)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
