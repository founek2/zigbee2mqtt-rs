// Schwaiger HAL400 — LED Schwaiger HAL400 GU10 dimmable, warm white
// Port of the zigbee-herdsman-converters definition (src/devices/schwaiger.ts, "HAL400").

device(#{
    zigbee_model: ["ZBT-DIMLight-GU100800"],
    model: "HAL400",
    vendor: "Schwaiger",
    description: "LED Schwaiger HAL400 GU10 dimmable, warm white",

    extend: [
        light(),
    ],
});
