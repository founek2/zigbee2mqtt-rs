// Gledopto GL-D-008P — Na Versiion smart led 9w downlight
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-D-008P").

device(#{
    zigbee_model: ["GL-D-008P"],
    model: "GL-D-008P",
    vendor: "Gledopto",
    description: "Na Versiion smart led 9w downlight",
    ota: true,

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{ range: [158, 495] }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
