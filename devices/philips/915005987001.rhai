// Philips 915005987001 — Hue White and color ambiance Gradient Signe table lamp (black)
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "915005987001").

device(#{
    zigbee_model: ["915005987001"],
    model: "915005987001",
    vendor: "Philips",
    description: "Hue White and color ambiance Gradient Signe table lamp (black)",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true, gradient: true }),
        identify(),
    ],
});
