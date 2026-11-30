// Philips 4090331P9 — Hue Ensis (white)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "4090331P9").

device(#{
    zigbee_model: ["LCP001", "LCP002", "4090331P9_01", "4090331P9_02", "929003053301_01", "929003053301_02", "929003785101_01", "929003785101_02"],
    model: "4090331P9",
    vendor: "Philips",
    description: "Hue Ensis (white)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
