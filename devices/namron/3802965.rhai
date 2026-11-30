// Namron 3802965 — LED 4,8W DIM GU10
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "3802965").

device(#{
    zigbee_model: ["3802965"],
    model: "3802965",
    vendor: "Namron",
    description: "LED 4,8W DIM GU10",

    extend: [
        light(),
    ],
});
