// Philips 4505848C5 — Hue white ambiance Within LED table light 
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "4505848C5").

device(#{
    zigbee_model: ["LTT002"],
    model: "4505848C5",
    vendor: "Philips",
    description: "Hue white ambiance Within LED table light ",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
