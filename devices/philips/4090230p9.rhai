// Philips 4090230P9 — Hue Liane (black)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "4090230P9").

device(#{
    zigbee_model: ["LCW002", "4090230P9", "929003053101"],
    model: "4090230P9",
    vendor: "Philips",
    description: "Hue Liane (black)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
