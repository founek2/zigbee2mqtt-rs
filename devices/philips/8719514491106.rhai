// Philips 8719514491106 — Hue white ambiance E14
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8719514491106").

device(#{
    zigbee_model: ["LTU001"],
    model: "8719514491106",
    vendor: "Philips",
    description: "Hue white ambiance E14",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
