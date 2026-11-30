// Philips 929003099101 — Hue white ambiance Aurelle rectangle panel light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003099101").

device(#{
    zigbee_model: ["929003099101"],
    model: "929003099101",
    vendor: "Philips",
    description: "Hue white ambiance Aurelle rectangle panel light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
