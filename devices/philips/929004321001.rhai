// Philips 929004321001 — Hue Play Floor lamp large
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929004321001").

device(#{
    zigbee_model: ["929004321001", "929004321101"],
    model: "929004321001",
    vendor: "Philips",
    description: "Hue Play Floor lamp large",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 454] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true, gradient: true }),
        identify(),
    ],
});
