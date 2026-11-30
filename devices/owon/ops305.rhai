// OWON OPS305 — Ceiling mounted Zigbee presence sensor
// Port of the zigbee-herdsman-converters definition (src/devices/owon.ts, "OPS305").

device(#{
    zigbee_model: ["OCP305", "OCP_305"],
    model: "OPS305",
    vendor: "OWON",
    description: "Ceiling mounted Zigbee presence sensor",

    extend: [
        occupancy(),
    ],
});
