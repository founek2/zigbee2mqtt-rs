// Philips 9290031512 — Hue White & Color Ambiance bulb
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "9290031512").

device(#{
    zigbee_model: ["LCO005"],
    model: "9290031512",
    vendor: "Philips",
    description: "Hue White & Color Ambiance bulb",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
