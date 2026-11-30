// Philips 3435011P7 — Hue white ambiance bathroom ceiling light Adore
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "3435011P7").

device(#{
    zigbee_model: ["LTC021"],
    model: "3435011P7",
    vendor: "Philips",
    description: "Hue white ambiance bathroom ceiling light Adore",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, effect: false, hue_effect: true }),
        identify(),
    ],
});
