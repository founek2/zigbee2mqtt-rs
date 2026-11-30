// LG Electronics B1027EB4Z01 — Smart bulb 3
// Port of the zigbee-herdsman-converters definition (src/devices/lg.ts, "B1027EB4Z01").

device(#{
    zigbee_model: ["B1027EB4Z01"],
    model: "B1027EB4Z01",
    vendor: "LG Electronics",
    description: "Smart bulb 3",

    extend: [
        light(),
    ],
});
