// Philips 915005987701 — Hue Gradient Signe floor lamp (wood)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "915005987701").

device(#{
    zigbee_model: ["929003479701", "915005987701", "929003479601"],
    model: "915005987701",
    vendor: "Philips",
    description: "Hue Gradient Signe floor lamp (wood)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true, gradient: true }),
        identify(),
    ],
});
