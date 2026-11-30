// Gledopto GL-C-004P — Zigbee LED Strip Light Kit
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-C-004P").

device(#{
    zigbee_model: ["GL-C-004P"],
    model: "GL-C-004P",
    vendor: "Gledopto",
    description: "Zigbee LED Strip Light Kit",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{ range: [158, 495] }, configure_reporting: true }),
    ],
});
