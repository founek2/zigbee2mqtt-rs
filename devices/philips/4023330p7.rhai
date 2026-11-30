// Philips 4023330P7 — Hue white ambiance suspension Amaze
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "4023330P7").

device(#{
    zigbee_model: ["LTP002", "929003054901"],
    model: "4023330P7",
    vendor: "Philips",
    description: "Hue white ambiance suspension Amaze",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, effect: false, hue_effect: true }),
        identify(),
    ],
});
