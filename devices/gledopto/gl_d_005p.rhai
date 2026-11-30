// Gledopto GL-D-005P — Zigbee 12W Downlight RGB+CCT (pro)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-D-005P").

device(#{
    zigbee_model: ["GL-D-005P"],
    model: "GL-D-005P",
    vendor: "Gledopto",
    description: "Zigbee 12W Downlight RGB+CCT (pro)",
    ota: true,

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{ range: [158, 495] }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
