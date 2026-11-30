// Salus Controls SR600 — Relay switch
// Port of the zigbee-herdsman-converters definition (src/devices/salus_controls.ts, "SR600").

device(#{
    zigbee_model: ["SR600"],
    model: "SR600",
    vendor: "Salus Controls",
    description: "Relay switch",
    ota: true,

    extend: [
        on_off(),
    ],
});
