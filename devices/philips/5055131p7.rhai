// Philips 5055131P7 — Hue Centura White (square)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "5055131P7").

device(#{
    zigbee_model: ["5055131P7"],
    model: "5055131P7",
    vendor: "Philips",
    description: "Hue Centura White (square)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
