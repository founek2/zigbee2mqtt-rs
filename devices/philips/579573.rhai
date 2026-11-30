// Philips 579573 — Hue White and Color Ambiance slim downlight 6"
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "579573").

device(#{
    zigbee_model: ["LCD007"],
    model: "579573",
    vendor: "Philips",
    description: "Hue White and Color Ambiance slim downlight 6\"",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [153, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
