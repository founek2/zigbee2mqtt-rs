// Philips 929004284702 — Hue Festavia permanent outdoor string lights
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929004284702").

device(#{
    zigbee_model: ["LCX030", "LCX048"],
    model: "929004284702",
    vendor: "Philips",
    description: "Hue Festavia permanent outdoor string lights",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true, gradient: true }),
        identify(),
    ],
});
