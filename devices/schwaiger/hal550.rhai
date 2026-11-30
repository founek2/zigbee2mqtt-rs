// Schwaiger HAL550 — Smart light bulb LED RGB dimmable GU10
// Port of the zigbee-herdsman-converters definition (src/devices/schwaiger.ts, "HAL550").

device(#{
    zigbee_model: ["ZBT-RGBWLight-GU100114"],
    model: "HAL550",
    vendor: "Schwaiger",
    description: "Smart light bulb LED RGB dimmable GU10",

    extend: [
        light(#{ color_temp: #{ range: [153, 555] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
    ],
});
