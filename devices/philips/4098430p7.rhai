// Philips 4098430P7 — Hue Being Pendant
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "4098430P7").

device(#{
    zigbee_model: ["LTP008"],
    model: "4098430P7",
    vendor: "Philips",
    description: "Hue Being Pendant",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, effect: false, hue_effect: true }),
        identify(),
    ],
});
