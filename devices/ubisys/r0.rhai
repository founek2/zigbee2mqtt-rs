// Ubisys R0 — Zigbee Router
// Port of the zigbee-herdsman-converters definition (src/devices/ubisys.ts, "R0").

device(#{
    zigbee_model: ["R0 (5501)"],
    model: "R0",
    vendor: "Ubisys",
    description: "Zigbee Router",
    ota: true,

    from_zigbee: [fz::linkquality_from_basic()],
});
