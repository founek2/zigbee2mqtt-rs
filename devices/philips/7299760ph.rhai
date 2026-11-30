// Philips 7299760PH — Hue Bloom
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "7299760PH").

device(#{
    zigbee_model: ["LLC012", "LLC011", "LLC013"],
    model: "7299760PH",
    vendor: "Philips",
    description: "Hue Bloom",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, color_temp: #{ range: [153, 500] }, effect: false, hue_effect: true }),
        identify(),
    ],
});
