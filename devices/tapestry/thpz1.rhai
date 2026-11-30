// Tapestry THPZ1 — Presence sensor Z1 occupancy and temperature/humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tapestry.ts, "THPZ1").

device(#{
    zigbee_model: ["Presence Z1"],
    model: "THPZ1",
    vendor: "Tapestry",
    description: "Presence sensor Z1 occupancy and temperature/humidity sensor",

    exposes: [
        e::occupancy(),
        e::temperature(),
        e::humidity(),
    ],

    from_zigbee: [fz::temperature(), fz::humidity(), fz::occupancy()],
});
