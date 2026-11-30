// CEL CGW-Z-0010 — Cortet range extender
// Port of the zigbee-herdsman-converters definition (src/devices/cel.ts, "CGW-Z-0010").

device(#{
    zigbee_model: ["Z10"],
    model: "CGW-Z-0010",
    vendor: "CEL",
    description: "Cortet range extender",

    from_zigbee: [fz::linkquality_from_basic()],
});
