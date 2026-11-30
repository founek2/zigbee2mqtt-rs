// Philips 8719514419155 — Hue G95 smart lamp E27
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8719514419155").

device(#{
    zigbee_model: ["LCO001"],
    model: "8719514419155",
    vendor: "Philips",
    description: "Hue G95 smart lamp E27",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
