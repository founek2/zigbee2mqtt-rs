// Philips 4080148P9 — Hue Signe table light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "4080148P9").

device(#{
    zigbee_model: ["4080148P9"],
    model: "4080148P9",
    vendor: "Philips",
    description: "Hue Signe table light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
