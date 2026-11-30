// Philips 3261331P7 — Hue white ambiance Still
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "3261331P7").

device(#{
    zigbee_model: ["LTC003"],
    model: "3261331P7",
    vendor: "Philips",
    description: "Hue white ambiance Still",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, effect: false, hue_effect: true }),
        identify(),
    ],
});
