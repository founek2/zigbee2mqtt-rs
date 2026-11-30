// Philips 9290038022 — Hue Impress outdoor wall light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290038022").

device(#{
    zigbee_model: ["929003802201"],
    model: "9290038022",
    vendor: "Philips",
    description: "Hue Impress outdoor wall light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
