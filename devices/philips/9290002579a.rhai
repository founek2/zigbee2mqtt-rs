// Philips 9290002579A — Hue white and color ambiance BR30
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290002579A").

device(#{
    zigbee_model: ["LCT002", "LCT011"],
    model: "9290002579A",
    vendor: "Philips",
    description: "Hue white and color ambiance BR30",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
