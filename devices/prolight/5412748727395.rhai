// Prolight 5412748727395 — GU10 spot dimmable
// Port of the zigbee-herdsman-converters definition (src/devices/prolight.ts, "5412748727395").

device(#{
    zigbee_model: ["PROLIGHT GU10 WARM WHITE"],
    model: "5412748727395",
    vendor: "Prolight",
    description: "GU10 spot dimmable",

    extend: [
        light(),
    ],
});
