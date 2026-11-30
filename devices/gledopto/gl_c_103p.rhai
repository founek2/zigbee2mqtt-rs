// Gledopto GL-C-103P — Zigbee LED controller (pro)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-C-103P").

device(#{
    zigbee_model: ["GL-C-103P"],
    model: "GL-C-103P",
    vendor: "Gledopto",
    description: "Zigbee LED controller (pro)",

    extend: [
        light(#{ color_temp: #{ range: [158, 495] }, color: true }),
    ],
});
