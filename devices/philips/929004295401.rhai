// Philips 929004295401 — Hue White and Color Ambiance E12 Full Spectrum Light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929004295401").

device(#{
    zigbee_model: ["LCE007"],
    model: "929004295401",
    vendor: "Philips",
    description: "Hue White and Color Ambiance E12 Full Spectrum Light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [50, 1000] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
