// Philips 915005997901 — Hue White & Color Ambiance Xamento L
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "915005997901").

device(#{
    zigbee_model: ["915005997901"],
    model: "915005997901",
    vendor: "Philips",
    description: "Hue White & Color Ambiance Xamento L",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
