// Philips 3216331P6 — Hue white ambiance Aurelle rectangle panel light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "3216331P6").

device(#{
    zigbee_model: ["3216331P6"],
    model: "3216331P6",
    vendor: "Philips",
    description: "Hue white ambiance Aurelle rectangle panel light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
