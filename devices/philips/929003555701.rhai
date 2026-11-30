// Philips 929003555701 — Hue White and Color Ambiance Play Gradient Light Tube Compact
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003555701").

device(#{
    zigbee_model: ["929003555701"],
    model: "929003555701",
    vendor: "Philips",
    description: "Hue White and Color Ambiance Play Gradient Light Tube Compact",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
