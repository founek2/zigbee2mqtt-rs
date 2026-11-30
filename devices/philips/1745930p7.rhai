// Philips 1745930P7 — Hue outdoor Impress wall lamp (low voltage)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "1745930P7").

device(#{
    zigbee_model: ["1745930P7"],
    model: "1745930P7",
    vendor: "Philips",
    description: "Hue outdoor Impress wall lamp (low voltage)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
