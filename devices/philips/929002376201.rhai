// Philips 929002376201 — Hue Iris (generation 2, black)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929002376201").

device(#{
    zigbee_model: ["929002376201"],
    model: "929002376201",
    vendor: "Philips",
    description: "Hue Iris (generation 2, black)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
