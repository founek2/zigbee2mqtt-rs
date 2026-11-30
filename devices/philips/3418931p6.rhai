// Philips 3418931P6 — Hue white ambiance Struana bathroom ceiling with bluetooth 2400lm
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "3418931P6").

device(#{
    zigbee_model: ["3418931P6"],
    model: "3418931P6",
    vendor: "Philips",
    description: "Hue white ambiance Struana bathroom ceiling with bluetooth 2400lm",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
