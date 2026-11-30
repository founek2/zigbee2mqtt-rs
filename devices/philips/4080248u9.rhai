// Philips 4080248U9 — Hue White and color ambiance Signe floor light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "4080248U9").

device(#{
    zigbee_model: ["4080248U9", "915005987201"],
    model: "4080248U9",
    vendor: "Philips",
    description: "Hue White and color ambiance Signe floor light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true, gradient: true }),
        identify(),
    ],
});
