// Gledopto GL-D-007P — Zigbee 12W anti-glare downlight RGB+CCT (pro)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-D-007P").

device(#{
    zigbee_model: ["GL-D-007P"],
    model: "GL-D-007P",
    vendor: "Gledopto",
    description: "Zigbee 12W anti-glare downlight RGB+CCT (pro)",
    ota: true,

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{ range: [158, 495] }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
