// Philips 4507748C5 — Hue Semeru Ambiance Pendant
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "4507748C5").

device(#{
    zigbee_model: ["LTP011"],
    model: "4507748C5",
    vendor: "Philips",
    description: "Hue Semeru Ambiance Pendant",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, effect: false, hue_effect: true }),
        identify(),
    ],
});
