// Philips 929003808501 — Centris Hue 2-spot white
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003808501").

device(#{
    zigbee_model: ["929003808501_01", "929003808501_02", "929003808501_03"],
    model: "929003808501",
    vendor: "Philips",
    description: "Centris Hue 2-spot white",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
