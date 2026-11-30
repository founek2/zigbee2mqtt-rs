// Philips 8719514434592 — Hue Play gradient lightstrip for PC 3x 24/27
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8719514434592").

device(#{
    zigbee_model: ["LCX007"],
    model: "8719514434592",
    vendor: "Philips",
    description: "Hue Play gradient lightstrip for PC 3x 24/27",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true, gradient: true }),
        identify(),
    ],
});
