// Philips 929004291501 — Hue white and color ambiance slim downlight 4 inch
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929004291501").

device(#{
    zigbee_model: ["LCD018"],
    model: "929004291501",
    vendor: "Philips",
    description: "Hue white and color ambiance slim downlight 4 inch",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [50, 1000] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
