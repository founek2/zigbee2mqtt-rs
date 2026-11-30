// Philips 6109331C5 — Hue white ambiance Apogee round
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "6109331C5").

device(#{
    zigbee_model: ["LTF002", "LTC010"],
    model: "6109331C5",
    vendor: "Philips",
    description: "Hue white ambiance Apogee round",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
