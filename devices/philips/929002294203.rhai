// Philips 929002294203 — Hue White and Color Ambiance E14 with bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929002294203").

device(#{
    zigbee_model: ["LCE002", "LCE006"],
    model: "929002294203",
    vendor: "Philips",
    description: "Hue White and Color Ambiance E14 with bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{  }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
