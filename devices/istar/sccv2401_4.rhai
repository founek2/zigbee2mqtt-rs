// iStar SCCV2401-4 — Zigbee 3.0 LED controller, dimmable RGBW
// Port of the zigbee-herdsman-converters definition (src/devices/istar.ts, "SCCV2401-4").

device(#{
    zigbee_model: ["iStar RGBW Light"],
    model: "SCCV2401-4",
    vendor: "iStar",
    description: "Zigbee 3.0 LED controller, dimmable RGBW",

    extend: [
        light(#{ color_temp: #{ range: [275, 295] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
    ],
});
