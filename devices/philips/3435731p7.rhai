// Philips 3435731P7 — Hue Adore white ambiance bathroom mirror
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "3435731P7").

device(#{
    zigbee_model: ["LTW018"],
    model: "3435731P7",
    vendor: "Philips",
    description: "Hue Adore white ambiance bathroom mirror",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
