// Viessmann ZK03839 — ViCare climate sensor
// Port of the zigbee-herdsman-converters definition (src/devices/viessmann.ts, "ZK03839").

device(#{
    zigbee_model: ["7637435"],
    model: "ZK03839",
    vendor: "Viessmann",
    description: "ViCare climate sensor",

    exposes: [
        e::battery(),
        e::temperature(),
        e::humidity(),
    ],

    from_zigbee: [fz::temperature(), fz::humidity(), fz::battery()],
});
