// Light Solutions 91-943-PRO-RGBCW — 5-in-1 RGBCCT LED controller
// Port of the zigbee-herdsman-converters definition (src/devices/lightsolutions.ts, "91-943-PRO-RGBCW").

device(#{
    zigbee_model: ["91-943-PRO-RGBCW"],
    model: "91-943-PRO-RGBCW",
    vendor: "Light Solutions",
    description: "5-in-1 RGBCCT LED controller",

    extend: [
        light(#{ color_temp: #{ range: [158, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
    ],
});
