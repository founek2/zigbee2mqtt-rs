// Philips 4033930P7 — Hue white ambiance suspension Fair
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "4033930P7").

device(#{
    zigbee_model: ["LTP003", "LTP001"],
    model: "4033930P7",
    vendor: "Philips",
    description: "Hue white ambiance suspension Fair",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, effect: false, hue_effect: true }),
        identify(),
    ],
});
