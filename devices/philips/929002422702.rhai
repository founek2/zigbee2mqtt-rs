// Philips 929002422702 — Hue Play gradient lightstrip 55
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929002422702").

device(#{
    zigbee_model: ["LCX001"],
    model: "929002422702",
    vendor: "Philips",
    description: "Hue Play gradient lightstrip 55",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true, gradient: true }),
        identify(),
    ],
});
