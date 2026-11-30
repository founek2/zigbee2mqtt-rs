// Philips 4090330P9 — Hue Ensis (black)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "4090330P9").

device(#{
    zigbee_model: ["4090330P9_01", "4090330P9_02", "929003052501_01", "929003052501_02", "929003785001_01", "929003785001_02"],
    model: "4090330P9",
    vendor: "Philips",
    description: "Hue Ensis (black)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
