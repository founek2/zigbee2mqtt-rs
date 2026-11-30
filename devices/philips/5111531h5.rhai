// Philips 5111531H5 — Garnea downlight
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "5111531H5").

device(#{
    zigbee_model: ["LTD012"],
    model: "5111531H5",
    vendor: "Philips",
    description: "Garnea downlight",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
