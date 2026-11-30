// Gledopto GL-P-101P — Zigbee pro constant current CCT LED driver
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-P-101P").

device(#{
    zigbee_model: ["GL-P-101P"],
    model: "GL-P-101P",
    vendor: "Gledopto",
    description: "Zigbee pro constant current CCT LED driver",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{ range: [158, 495] } }),
    ],
});
