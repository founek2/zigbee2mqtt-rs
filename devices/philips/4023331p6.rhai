// Philips 4023331P6 — Hue white ambiance Amaze
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "4023331P6").

device(#{
    zigbee_model: ["4023331P6"],
    model: "4023331P6",
    vendor: "Philips",
    description: "Hue white ambiance Amaze",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
