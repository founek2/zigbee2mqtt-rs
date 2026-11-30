// Philips 4090631P7 — Hue Flourish white and color ambiance pendant light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "4090631P7").

device(#{
    zigbee_model: ["LCP003"],
    model: "4090631P7",
    vendor: "Philips",
    description: "Hue Flourish white and color ambiance pendant light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
