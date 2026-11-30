// Philips 8720169392182 — Hue Essential White and Color Ambiance A60
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8720169392182").

device(#{
    zigbee_model: ["LCA016"],
    model: "8720169392182",
    vendor: "Philips",
    description: "Hue Essential White and Color Ambiance A60",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 447] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
