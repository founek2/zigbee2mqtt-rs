// Philips 5996611U5 — Hue white and color ambiance 5/6" retrofit recessed downlight
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "5996611U5").

device(#{
    zigbee_model: ["LCD002"],
    model: "5996611U5",
    vendor: "Philips",
    description: "Hue white and color ambiance 5/6\" retrofit recessed downlight",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
