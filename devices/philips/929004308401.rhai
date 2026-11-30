// Philips 929004308401 — Hue White and Color Ambiance Lucca Outdoor wall light
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929004308401").

device(#{
    zigbee_model: ["929004308401"],
    model: "929004308401",
    vendor: "Philips",
    description: "Hue White and Color Ambiance Lucca Outdoor wall light",
    ota: true,

    extend: [
        philips_light(#{ turns_off_at_brightness1: true, color_temp: #{ range: [50, 1000] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true }, effect: false, hue_effect: true }),
        identify(),
    ],
});
