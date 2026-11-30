// Immax 07001L/07005B — Neo SMART LED E14 5W warm white, dimmable, Zigbee 3.0
// Port of the zigbee-herdsman-converters definition (src/devices/immax.ts, "07001L/07005B").

device(#{
    zigbee_model: ["IM-Z3.0-DIM"],
    model: "07001L/07005B",
    vendor: "Immax",
    description: "Neo SMART LED E14 5W warm white, dimmable, Zigbee 3.0",

    extend: [
        light(),
    ],
});
