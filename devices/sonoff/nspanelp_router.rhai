// SONOFF NSPanelP-Router — Router
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).

device(#{
    zigbee_model: ["NSPanelP-Router", "Cuber ZLI Router"],
    model: "NSPanelP-Router",
    vendor: "SONOFF",
    description: "Router",
    from_zigbee: [fz::linkquality_from_basic()],
    to_zigbee: [],
    exposes: [],
});
