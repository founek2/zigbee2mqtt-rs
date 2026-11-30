// Philips 4505748C5 — Hue Ambiance Pendant
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "4505748C5").

device(#{
    zigbee_model: ["LTP007"],
    model: "4505748C5",
    vendor: "Philips",
    description: "Hue Ambiance Pendant",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, effect: false, hue_effect: true }),
        identify(),
    ],
});
