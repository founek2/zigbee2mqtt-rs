// Philips 929003736401 — Hue Datura - Rectangular
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003736401").

device(#{
    zigbee_model: ["929003736401_01", "929003736401_02"],
    model: "929003736401",
    vendor: "Philips",
    description: "Hue Datura - Rectangular",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
