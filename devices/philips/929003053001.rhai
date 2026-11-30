// Philips 929003053001 — Hue Sana wall light (white)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003053001").

device(#{
    zigbee_model: ["929003053001"],
    model: "929003053001",
    vendor: "Philips",
    description: "Hue Sana wall light (white)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
