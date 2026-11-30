// Smartenit ZBHT-1 — Temperature & humidity sensor 
// Port of the zigbee-herdsman-converters definition (src/devices/smartenit.ts, "ZBHT-1").

device(#{
    zigbee_model: ["ZBHT-1"],
    model: "ZBHT-1",
    vendor: "Smartenit",
    description: "Temperature & humidity sensor ",

    exposes: [
        e::battery(),
        e::temperature(),
        e::humidity(),
    ],

    from_zigbee: [fz::battery(), fz::temperature(), fz::humidity()],
});
