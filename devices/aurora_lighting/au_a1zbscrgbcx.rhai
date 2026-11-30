// Aurora Lighting AU-A1ZBSCRGBCX — RGBW LED strip controller
// Port of the zigbee-herdsman-converters definition (src/devices/aurora_lighting.ts, "AU-A1ZBSCRGBCX").

device(#{
    zigbee_model: ["RGBCXStrip50AU"],
    model: "AU-A1ZBSCRGBCX",
    vendor: "Aurora Lighting",
    description: "RGBW LED strip controller",

    extend: [
        light(#{ color_temp: #{ range: [166, 400] }, color: #{ modes: ["hs"] } }),
    ],
});
