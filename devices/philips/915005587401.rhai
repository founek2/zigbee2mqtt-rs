// Philips 915005587401 — Hue white ambiance Adore light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "915005587401").

device(#{
    zigbee_model: ["LTW017"],
    model: "915005587401",
    vendor: "Philips",
    description: "Hue white ambiance Adore light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, effect: false, hue_effect: true }),
        identify(),
    ],
});
