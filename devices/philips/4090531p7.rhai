// Philips 4090531P7 — Hue Flourish white and color ambiance ceiling light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "4090531P7").

device(#{
    zigbee_model: ["LCC001"],
    model: "4090531P7",
    vendor: "Philips",
    description: "Hue Flourish white and color ambiance ceiling light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
