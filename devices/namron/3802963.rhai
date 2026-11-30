// Namron 3802963 — LED 5,3W DIM E14
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "3802963").

device(#{
    zigbee_model: ["3802963"],
    model: "3802963",
    vendor: "Namron",
    description: "LED 5,3W DIM E14",

    extend: [
        light(),
    ],
});
