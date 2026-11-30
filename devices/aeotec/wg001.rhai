// Aeotec WG001 — Range extender Zi
// Port of the zigbee-herdsman-converters definition (src/devices/aeotec.ts, "WG001").

device(#{
    zigbee_model: ["WG001-Z01"],
    model: "WG001",
    vendor: "Aeotec",
    description: "Range extender Zi",

    from_zigbee: [fz::linkquality_from_basic()],
});
