// Philips 4503748C6 — Hue white ambiance Muscari ceiling light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "4503748C6").

device(#{
    zigbee_model: ["4503748C6"],
    model: "4503748C6",
    vendor: "Philips",
    description: "Hue white ambiance Muscari ceiling light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
