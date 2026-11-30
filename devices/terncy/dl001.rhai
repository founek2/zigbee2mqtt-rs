// TERNCY DL001 — Two color temperature intelligent downlight
// Port of the zigbee-herdsman-converters definition (src/devices/terncy.ts, "DL001").

device(#{
    zigbee_model: ["DL001"],
    model: "DL001",
    vendor: "TERNCY",
    description: "Two color temperature intelligent downlight",

    extend: [
        light(#{ color_temp: #{ range: [156, 476] } }),
    ],
});
