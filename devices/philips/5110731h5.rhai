// Philips 5110731H5 — Hue white ambiance Garnea downlight
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "5110731H5").

device(#{
    zigbee_model: ["LTD007"],
    model: "5110731H5",
    vendor: "Philips",
    description: "Hue white ambiance Garnea downlight",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
