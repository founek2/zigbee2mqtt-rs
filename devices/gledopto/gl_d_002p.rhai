// Gledopto GL-D-002P — Zigbee 6W Downlight RGB+CCT (pro CRI>90)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-D-002P").

device(#{
    zigbee_model: ["GL-D-002P"],
    model: "GL-D-002P",
    vendor: "Gledopto",
    description: "Zigbee 6W Downlight RGB+CCT (pro CRI>90)",
    ota: true,

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{ range: [158, 495] }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
