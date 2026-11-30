// Philips 929002376301 — Hue Iris rose limited edition (generation 4) 
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929002376301").

device(#{
    zigbee_model: ["929002376301"],
    model: "929002376301",
    vendor: "Philips",
    description: "Hue Iris rose limited edition (generation 4) ",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
