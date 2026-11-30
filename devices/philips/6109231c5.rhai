// Philips 6109231C5 — Hue white ambiance Apogee square
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "6109231C5").

device(#{
    zigbee_model: ["LTF001", "LTC009"],
    model: "6109231C5",
    vendor: "Philips",
    description: "Hue white ambiance Apogee square",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
