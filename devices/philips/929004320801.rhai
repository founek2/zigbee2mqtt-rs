// Philips 929004320801 — Hue Play Floor lamp large
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929004320801").

device(#{
    zigbee_model: ["929004320801"],
    model: "929004320801",
    vendor: "Philips",
    description: "Hue Play Floor lamp large",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true, gradient: true }),
        identify(),
    ],
});
