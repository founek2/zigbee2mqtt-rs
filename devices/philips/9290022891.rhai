// Philips 9290022891 — Hue Lily outdoor led strip
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290022891").

device(#{
    zigbee_model: ["LCL003"],
    model: "9290022891",
    vendor: "Philips",
    description: "Hue Lily outdoor led strip",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
