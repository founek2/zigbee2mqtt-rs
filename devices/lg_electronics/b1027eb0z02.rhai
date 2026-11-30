// LG Electronics B1027EB0Z02 — Smart bulb 2
// Port of the zigbee-herdsman-converters definition (src/devices/lg.ts, "B1027EB0Z02").

device(#{
    zigbee_model: ["B1027EB0Z02"],
    model: "B1027EB0Z02",
    vendor: "LG Electronics",
    description: "Smart bulb 2",

    extend: [
        light(),
    ],
});
