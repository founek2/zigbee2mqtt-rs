// Philips 929003045501 — Hue Centura recessed spotlight white and color ambiance GU10 (black)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003045501").

device(#{
    zigbee_model: ["929003045501_01", "929003045501_02", "929003045501_03"],
    model: "929003045501",
    vendor: "Philips",
    description: "Hue Centura recessed spotlight white and color ambiance GU10 (black)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
