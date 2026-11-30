// Philips 5996311U5 — Hue white ambiance 4" retrofit recessed downlight
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "5996311U5").

device(#{
    zigbee_model: ["LTD009"],
    model: "5996311U5",
    vendor: "Philips",
    description: "Hue white ambiance 4\" retrofit recessed downlight",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, effect: false, hue_effect: true }),
        identify(),
    ],
});
