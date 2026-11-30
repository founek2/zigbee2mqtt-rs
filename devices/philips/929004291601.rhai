// Philips 929004291601 — Akari downlight (black)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929004291601").

device(#{
    zigbee_model: ["LCD012"],
    model: "929004291601",
    vendor: "Philips",
    description: "Akari downlight (black)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
