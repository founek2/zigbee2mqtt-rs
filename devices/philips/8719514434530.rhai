// Philips 8719514434530 — Hue Play gradient lightstrip for PC
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8719514434530").

device(#{
    zigbee_model: ["LCX006"],
    model: "8719514434530",
    vendor: "Philips",
    description: "Hue Play gradient lightstrip for PC",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true, gradient: true }),
        identify(),
    ],
});
