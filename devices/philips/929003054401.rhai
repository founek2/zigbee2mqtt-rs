// Philips 929003054401 — Hue white ambiance suspension Fair
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003054401").

device(#{
    zigbee_model: ["929003054401"],
    model: "929003054401",
    vendor: "Philips",
    description: "Hue white ambiance suspension Fair",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
