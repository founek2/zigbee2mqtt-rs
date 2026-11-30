// Gledopto GL-G-005P — Zigbee 7W garden light Pro RGB+CCT
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-G-005P").

device(#{
    zigbee_model: ["GL-G-005P"],
    model: "GL-G-005P",
    vendor: "Gledopto",
    description: "Zigbee 7W garden light Pro RGB+CCT",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{ range: [158, 495] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
    ],
});
