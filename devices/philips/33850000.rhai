// Philips 33850000 — Philips Hue white ambiance pillar spot (1 spot)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "33850000").

device(#{
    zigbee_model: ["929003046801"],
    model: "33850000",
    vendor: "Philips",
    description: "Philips Hue white ambiance pillar spot (1 spot)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
