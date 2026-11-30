// Philips 5996411U5 — Hue white ambiance 5/6" retrofit recessed downlight
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "5996411U5").

device(#{
    zigbee_model: ["LTD010"],
    model: "5996411U5",
    vendor: "Philips",
    description: "Hue white ambiance 5/6\" retrofit recessed downlight",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
