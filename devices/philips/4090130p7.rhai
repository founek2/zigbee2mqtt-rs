// Philips 4090130P7 — Hue Sana
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "4090130P7").

device(#{
    zigbee_model: ["LCW001"],
    model: "4090130P7",
    vendor: "Philips",
    description: "Hue Sana",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
