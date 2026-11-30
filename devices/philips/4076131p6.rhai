// Philips 4076131P6 — Hue white ambiance suspension Cher with bluetooth 3000lm
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "4076131P6").

device(#{
    zigbee_model: ["4076131P6"],
    model: "4076131P6",
    vendor: "Philips",
    description: "Hue white ambiance suspension Cher with bluetooth 3000lm",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
