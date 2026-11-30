// Philips 8718699703424 — Hue white and color ambiance LightStrip plus
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8718699703424").

device(#{
    zigbee_model: ["LCL001", "LCL006", "LCL007"],
    model: "8718699703424",
    vendor: "Philips",
    description: "Hue white and color ambiance LightStrip plus",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
