// Philips 929002376801 — Hue Iris kobber limited edition (generation 4)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929002376801").

device(#{
    zigbee_model: ["929002376801"],
    model: "929002376801",
    vendor: "Philips",
    description: "Hue Iris kobber limited edition (generation 4)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
