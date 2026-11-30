// GIDEALED ZC05M — Smart Zigbee RGB LED strip controller
// Port of the zigbee-herdsman-converters definition (src/devices/gidealed.ts, "ZC05M").

device(#{
    zigbee_model: ["A11"],
    model: "ZC05M",
    vendor: "GIDEALED",
    description: "Smart Zigbee RGB LED strip controller",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
