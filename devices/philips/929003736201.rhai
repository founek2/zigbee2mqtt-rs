// Philips 929003736201 — Hue Datura - Round small Rev1
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003736201").

device(#{
    zigbee_model: ["929003736201_01", "929003736201_02"],
    model: "929003736201",
    vendor: "Philips",
    description: "Hue Datura - Round small Rev1",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
