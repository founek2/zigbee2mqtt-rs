// Philips 5045131P7 — Hue Centura
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "5045131P7").

device(#{
    zigbee_model: ["5045131P7"],
    model: "5045131P7",
    vendor: "Philips",
    description: "Hue Centura",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
