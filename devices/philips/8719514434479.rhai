// Philips 8719514434479 — Hue Play gradient lightstrip for PC
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8719514434479").

device(#{
    zigbee_model: ["LCX005"],
    model: "8719514434479",
    vendor: "Philips",
    description: "Hue Play gradient lightstrip for PC",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true, gradient: true }),
        identify(),
    ],
});
