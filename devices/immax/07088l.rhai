// Immax 07088L — Neo SMART LED filament E27 6.3W warm white, dimmable, Zigbee 3.0
// Port of the zigbee-herdsman-converters definition (src/devices/immax.ts, "07088L").

device(#{
    zigbee_model: ["E27-filament-Dim-ZB3.0"],
    model: "07088L",
    vendor: "Immax",
    description: "Neo SMART LED filament E27 6.3W warm white, dimmable, Zigbee 3.0",

    extend: [
        light(),
    ],
});
