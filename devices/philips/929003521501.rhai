// Philips 929003521501 — Hue Go portable table lamp black
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003521501").

device(#{
    zigbee_model: ["929003521501"],
    model: "929003521501",
    vendor: "Philips",
    description: "Hue Go portable table lamp black",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
