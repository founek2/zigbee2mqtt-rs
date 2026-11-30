// Viessmann 7963223 — ViCare climate sensor
// Port of the zigbee-herdsman-converters definition (src/devices/viessmann.ts, "7963223").

device(#{
    zigbee_model: ["7963223"],
    model: "7963223",
    vendor: "Viessmann",
    description: "ViCare climate sensor",

    exposes: [
        e::battery(),
        e::temperature(),
        e::humidity(),
    ],

    from_zigbee: [fz::temperature(), fz::humidity(), fz::battery()],
});
