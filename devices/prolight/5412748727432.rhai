// Prolight 5412748727432 — E27 filament bulb dimmable
// Port of the zigbee-herdsman-converters definition (src/devices/prolight.ts, "5412748727432").

device(#{
    zigbee_model: ["PROLIGHT E27 WARM WHITE CLEAR"],
    model: "5412748727432",
    vendor: "Prolight",
    description: "E27 filament bulb dimmable",

    extend: [
        light(),
    ],
});
