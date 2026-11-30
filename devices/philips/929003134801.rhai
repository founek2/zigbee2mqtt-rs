// Philips 929003134801 — Hue white ambiance 6" downlight
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003134801").

device(#{
    zigbee_model: ["LTD008"],
    model: "929003134801",
    vendor: "Philips",
    description: "Hue white ambiance 6\" downlight",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
