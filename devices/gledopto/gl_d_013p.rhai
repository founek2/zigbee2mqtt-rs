// Gledopto GL-D-013P — Zigbee 6W Downlight RGB+CCT (pro)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-D-013P").

device(#{
    zigbee_model: ["GL-D-013P"],
    model: "GL-D-013P",
    vendor: "Gledopto",
    description: "Zigbee 6W Downlight RGB+CCT (pro)",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [158, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
        identify(),
    ],
});
