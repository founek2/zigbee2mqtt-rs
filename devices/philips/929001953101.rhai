// Philips 929001953101 — Hue White and Color Ambiance GU10
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929001953101").

device(#{
    zigbee_model: ["LCG002", "929003047701", "929003526202_01", "929003526202_02", "929003526202_03", "929003526101"],
    model: "929001953101",
    vendor: "Philips",
    description: "Hue White and Color Ambiance GU10",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
