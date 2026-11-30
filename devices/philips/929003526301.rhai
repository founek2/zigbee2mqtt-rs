// Philips 929003526301 — Hue White & Color Ambiance Xamento M
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003526301").

device(#{
    zigbee_model: ["929003526301"],
    model: "929003526301",
    vendor: "Philips",
    description: "Hue White & Color Ambiance Xamento M",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
