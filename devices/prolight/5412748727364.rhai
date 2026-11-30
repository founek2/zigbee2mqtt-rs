// Prolight 5412748727364 — E27 bulb dimmable
// Port of the zigbee-herdsman-converters definition (src/devices/prolight.ts, "5412748727364").

device(#{
    zigbee_model: ["PROLIGHT E27 WARM WHITE"],
    model: "5412748727364",
    vendor: "Prolight",
    description: "E27 bulb dimmable",

    extend: [
        light(),
    ],
});
