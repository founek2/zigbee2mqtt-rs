// Philips 929003045201 — Hue White and Color Ambiance GU10 (Centura - White)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003045201").

device(#{
    zigbee_model: ["929003045201_01", "929003045201_02", "929003045201_03"],
    model: "929003045201",
    vendor: "Philips",
    description: "Hue White and Color Ambiance GU10 (Centura - White)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
