// Namron 3802960 — LED 9W DIM E27
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "3802960").

device(#{
    zigbee_model: ["3802960"],
    model: "3802960",
    vendor: "Namron",
    description: "LED 9W DIM E27",

    extend: [
        light(),
    ],
});
