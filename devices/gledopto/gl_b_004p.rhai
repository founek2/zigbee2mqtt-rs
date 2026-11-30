// Gledopto GL-B-004P — Filament LED light bulb E27 G95 7W pro
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-B-004P").

device(#{
    zigbee_model: ["GL-B-004P"],
    model: "GL-B-004P",
    vendor: "Gledopto",
    description: "Filament LED light bulb E27 G95 7W pro",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{ range: [158, 495] } }),
    ],
});
