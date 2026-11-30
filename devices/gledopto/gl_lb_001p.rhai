// Gledopto GL-LB-001P — Zigbee USB LED bar RGB+CCT (pro)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-LB-001P").

device(#{
    zigbee_model: ["GL-LB-001P"],
    model: "GL-LB-001P",
    vendor: "Gledopto",
    description: "Zigbee USB LED bar RGB+CCT (pro)",

    extend: [
        gledopto_light(#{ power_on_behavior: true, color_temp: #{ range: [158, 495] }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
