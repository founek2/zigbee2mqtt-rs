// Rademacher RDM-35274001 — addZ white + colour E27 LED
// Port of the zigbee-herdsman-converters definition (src/devices/rademacher.ts, "RDM-35274001").

device(#{
    zigbee_model: ["RDM-35274001"],
    model: "RDM-35274001",
    vendor: "Rademacher",
    description: "addZ white + colour E27 LED",

    extend: [
        light(#{ color_temp: #{ range: [153, 555] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
    ],
});
