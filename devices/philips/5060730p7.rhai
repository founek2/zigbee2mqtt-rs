// Philips 5060730P7 — Hue White & Color ambience Centris ceiling light (4 spots)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "5060730P7").

device(#{
    zigbee_model: ["5060730P7_01", "5060730P7_02", "5060730P7_03", "5060730P7_04", "5060730P7_05"],
    model: "5060730P7",
    vendor: "Philips",
    description: "Hue White & Color ambience Centris ceiling light (4 spots)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
