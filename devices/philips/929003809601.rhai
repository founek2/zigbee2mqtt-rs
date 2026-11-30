// Philips 929003809601 — Hue Centura White and Color (with Bluetooth)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929003809601").

device(#{
    zigbee_model: ["929003809601"],
    model: "929003809601",
    vendor: "Philips",
    description: "Hue Centura White and Color (with Bluetooth)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
