// Philips 3216131P5 — Hue white ambiance Aurelle square panel light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "3216131P5").

device(#{
    zigbee_model: ["LTC013"],
    model: "3216131P5",
    vendor: "Philips",
    description: "Hue white ambiance Aurelle square panel light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, effect: false, hue_effect: true }),
        identify(),
    ],
});
