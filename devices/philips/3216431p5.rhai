// Philips 3216431P5 — Hue white ambiance Aurelle round panel light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "3216431P5").

device(#{
    zigbee_model: ["LTC016"],
    model: "3216431P5",
    vendor: "Philips",
    description: "Hue white ambiance Aurelle round panel light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, effect: false, hue_effect: true }),
        identify(),
    ],
});
