// Philips 1745530P7 — Hue Nyro
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "1745530P7").

device(#{
    zigbee_model: ["1745530P7"],
    model: "1745530P7",
    vendor: "Philips",
    description: "Hue Nyro",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
