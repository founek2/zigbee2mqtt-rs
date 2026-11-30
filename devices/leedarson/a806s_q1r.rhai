// Leedarson A806S-Q1R — LED E27 tunable white
// Port of the zigbee-herdsman-converters definition (src/devices/leedarson.ts, "A806S-Q1R").

device(#{
    zigbee_model: ["ZHA-DimmableLight"],
    model: "A806S-Q1R",
    vendor: "Leedarson",
    description: "LED E27 tunable white",

    extend: [
        light(),
    ],
});
