// Gledopto GL-G-003P — 7W garden light pro
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-G-003P").

device(#{
    zigbee_model: ["GL-G-003P"],
    model: "GL-G-003P",
    vendor: "Gledopto",
    description: "7W garden light pro",
    ota: true,

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{ range: [158, 495] }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
