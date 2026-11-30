// Philips 3216331P5 — Hue white ambiance Aurelle rectangle panel light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "3216331P5").

device(#{
    zigbee_model: ["LTC015"],
    model: "3216331P5",
    vendor: "Philips",
    description: "Hue white ambiance Aurelle rectangle panel light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, hue_effect: false }),
        identify(),
    ],
});
