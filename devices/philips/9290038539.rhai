// Philips 9290038539 — Hue White and color ambiance A21 - E26 smart bulb - 1600
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290038539").

device(#{
    zigbee_model: ["LCA015"],
    model: "9290038539",
    vendor: "Philips",
    description: "Hue White and color ambiance A21 - E26 smart bulb - 1600",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [50, 1000] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
