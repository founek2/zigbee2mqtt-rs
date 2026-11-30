// Philips 915005733701 — Hue White and color ambiance Play Lightbar
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "915005733701").

device(#{
    zigbee_model: ["LCT024", "440400982841", "440400982842", "440400982843", "PCM002"],
    model: "915005733701",
    vendor: "Philips",
    description: "Hue White and color ambiance Play Lightbar",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
