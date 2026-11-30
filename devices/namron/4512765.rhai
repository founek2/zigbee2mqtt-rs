// Namron 4512765 — Zigbee humidity and temperature Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4512765").

device(#{
    zigbee_model: ["4512765"],
    model: "4512765",
    vendor: "Namron",
    description: "Zigbee humidity and temperature Sensor",

    exposes: [
        e::battery(),
        e::temperature(),
        e::humidity(),
    ],

    from_zigbee: [fz::battery(), fz::temperature(), fz::humidity()],
});
