// Philips 3402831P7 — Hue white ambiance bathroom mirror light Adore
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "3402831P7").

device(#{
    zigbee_model: ["3402831P7"],
    model: "3402831P7",
    vendor: "Philips",
    description: "Hue white ambiance bathroom mirror light Adore",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, effect: false, hue_effect: true }),
        identify(),
    ],
});
