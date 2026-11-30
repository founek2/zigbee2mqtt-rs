// Philips 4080148P7 — Hue Signe table light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "4080148P7").

device(#{
    zigbee_model: ["LCT020"],
    model: "4080148P7",
    vendor: "Philips",
    description: "Hue Signe table light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
