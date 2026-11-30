// Rademacher 35104001 — addZ white + colour
// Port of the zigbee-herdsman-converters definition (src/devices/rademacher.ts, "35104001").

device(#{
    zigbee_model: ["RDM-35104001"],
    model: "35104001",
    vendor: "Rademacher",
    description: "addZ white + colour",

    extend: [
        light(#{ color_temp: #{ range: [153, 555] }, color: true }),
    ],
});
