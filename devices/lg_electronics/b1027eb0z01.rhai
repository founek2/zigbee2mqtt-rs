// LG Electronics B1027EB0Z01 — Smart bulb 1
// Port of the zigbee-herdsman-converters definition (src/devices/lg.ts, "B1027EB0Z01").

device(#{
    zigbee_model: ["B1027EB0Z01"],
    model: "B1027EB0Z01",
    vendor: "LG Electronics",
    description: "Smart bulb 1",

    extend: [
        light(),
    ],
});
