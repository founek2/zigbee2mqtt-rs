// Innr FL 250 C — Lightstrip colour, 5m
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "FL 250 C").

device(#{
    zigbee_model: ["FL 250 C"],
    model: "FL 250 C",
    vendor: "Innr",
    description: "Lightstrip colour, 5m",
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [50, 1000] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
    ],
});
