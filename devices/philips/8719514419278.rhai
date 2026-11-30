// Philips 8719514419278 — Hue Ellipse E27 smart bulb
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8719514419278").

device(#{
    zigbee_model: ["LCZ001", "LCZ002"],
    model: "8719514419278",
    vendor: "Philips",
    description: "Hue Ellipse E27 smart bulb",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
