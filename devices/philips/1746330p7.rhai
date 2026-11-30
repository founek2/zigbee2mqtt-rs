// Philips 1746330P7 — Hue Appear outdoor wall light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "1746330P7").

device(#{
    zigbee_model: ["1746330P7", "1746330V7", "1746347P7"],
    model: "1746330P7",
    vendor: "Philips",
    description: "Hue Appear outdoor wall light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
