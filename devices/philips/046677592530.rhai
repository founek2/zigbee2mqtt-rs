// Philips 046677592530 — Hue Essential White and Color Ambiance A19
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "046677592530").

device(#{
    zigbee_model: ["LCA017"],
    model: "046677592530",
    vendor: "Philips",
    description: "Hue Essential White and Color Ambiance A19",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 447] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
