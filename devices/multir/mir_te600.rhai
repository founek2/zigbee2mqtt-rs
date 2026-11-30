// MultIR MIR-TE600 — Temperature sensor
// Port of the zigbee-herdsman-converters definition (src/devices/multir.ts, "MIR-TE600").

device(#{
    zigbee_model: ["MIR-TE600"],
    model: "MIR-TE600",
    vendor: "MultIR",
    description: "Temperature sensor",
    multi_endpoint: true,

    extend: [
        battery(),
        temperature(),
        humidity(),
    ],
});
