// Philips 9290037121 — Hue White and Color Ambiance slim downlight 90mm
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290037121").

device(#{
    zigbee_model: ["LCD008"],
    model: "9290037121",
    vendor: "Philips",
    description: "Hue White and Color Ambiance slim downlight 90mm",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
