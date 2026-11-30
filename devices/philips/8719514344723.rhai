// Philips 8719514344723 — Akari downlight
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8719514344723").

device(#{
    zigbee_model: ["LCD003"],
    model: "8719514344723",
    vendor: "Philips",
    description: "Akari downlight",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
