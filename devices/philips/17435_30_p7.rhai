// Philips 17435/30/P7 — Hue Discover white and color ambiance flood light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "17435/30/P7").

device(#{
    zigbee_model: ["1743530P7", "1743530V7"],
    model: "17435/30/P7",
    vendor: "Philips",
    description: "Hue Discover white and color ambiance flood light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
