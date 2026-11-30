// Philips 929003053201 — Hue Liane (white)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003053201").

device(#{
    zigbee_model: ["929003053201"],
    model: "929003053201",
    vendor: "Philips",
    description: "Hue Liane (white)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
