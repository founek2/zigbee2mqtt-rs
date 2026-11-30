// Philips 929003816901 — Philips Hue indoor 10 Ft smart LED solo lightstrip
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003816901").

device(#{
    zigbee_model: ["LCL008"],
    model: "929003816901",
    vendor: "Philips",
    description: "Philips Hue indoor 10 Ft smart LED solo lightstrip",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
