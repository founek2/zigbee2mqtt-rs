// Ynoa LA-GU10-RGBW — Smart LED GU10 RGB CCT
// Port of the zigbee-herdsman-converters definition (src/devices/ynoa.ts, "LA-GU10-RGBW").

device(#{
    zigbee_model: ["ZBT-RGBWLight-M0000"],
    model: "LA-GU10-RGBW",
    vendor: "Ynoa",
    description: "Smart LED GU10 RGB CCT",

    extend: [
        light(#{ color_temp: #{ range: [153, 526] }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
