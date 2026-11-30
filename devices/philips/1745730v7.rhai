// Philips 1745730V7 — Hue Econic outdoor Pedestal
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "1745730V7").

device(#{
    zigbee_model: ["1745730V7"],
    model: "1745730V7",
    vendor: "Philips",
    description: "Hue Econic outdoor Pedestal",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
