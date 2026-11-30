// Philips 8718696174548 — Hue Sana wall lamp with Bluetooth white
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8718696174548").

device(#{
    zigbee_model: ["4090131P9"],
    model: "8718696174548",
    vendor: "Philips",
    description: "Hue Sana wall lamp with Bluetooth white",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
