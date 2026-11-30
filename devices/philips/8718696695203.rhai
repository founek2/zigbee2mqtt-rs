// Philips 8718696695203 — Hue white ambiance E14
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8718696695203").

device(#{
    zigbee_model: ["LTW012"],
    model: "8718696695203",
    vendor: "Philips",
    description: "Hue white ambiance E14",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
