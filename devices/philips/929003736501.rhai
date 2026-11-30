// Philips 929003736501 — Hue Datura LED ceiling panel large round
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003736501").

device(#{
    zigbee_model: ["929003736501_01", "929003736501_02"],
    model: "929003736501",
    vendor: "Philips",
    description: "Hue Datura LED ceiling panel large round",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
