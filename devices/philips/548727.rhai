// Philips 548727 — Hue White and Color Ambiance BR30 with bluetooth
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "548727").

device(#{
    zigbee_model: ["LCB001"],
    model: "548727",
    vendor: "Philips",
    description: "Hue White and Color Ambiance BR30 with bluetooth",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
