// Philips 9290022890 — Hue white and color ambiance LightStrip outdoor 2m
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290022890").

device(#{
    zigbee_model: ["LCL002"],
    model: "9290022890",
    vendor: "Philips",
    description: "Hue white and color ambiance LightStrip outdoor 2m",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
