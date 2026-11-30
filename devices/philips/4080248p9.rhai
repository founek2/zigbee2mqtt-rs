// Philips 4080248P9 — Hue Signe floor light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "4080248P9").

device(#{
    zigbee_model: ["4080248P9"],
    model: "4080248P9",
    vendor: "Philips",
    description: "Hue Signe floor light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
