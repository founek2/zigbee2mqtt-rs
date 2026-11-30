// Philips 8720169364066 — Hue White and Color Ambiance A60 - E27 smart bulb- 1100
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8720169364066").

device(#{
    zigbee_model: ["LCA011"],
    model: "8720169364066",
    vendor: "Philips",
    description: "Hue White and Color Ambiance A60 - E27 smart bulb- 1100",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [50, 1000] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
