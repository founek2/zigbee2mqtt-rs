// Philips 929003047501 — Centura recessed spotlight
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003047501").

device(#{
    zigbee_model: ["929003047501"],
    model: "929003047501",
    vendor: "Philips",
    description: "Centura recessed spotlight",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
