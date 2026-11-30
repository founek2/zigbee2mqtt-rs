// Rademacher 35144001 — addZ white + colour
// Port of the zigbee-herdsman-converters definition (src/devices/rademacher.ts, "35144001").

device(#{
    zigbee_model: ["RDM-35144001"],
    model: "35144001",
    vendor: "Rademacher",
    description: "addZ white + colour",

    extend: [
        light(#{ color_temp: #{ range: [153, 555] }, color: true }),
    ],
});
