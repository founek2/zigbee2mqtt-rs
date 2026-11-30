// Hive FWGU10Bulb02UK — GU10 warm white
// Port of the zigbee-herdsman-converters definition (src/devices/hive.ts, "FWGU10Bulb02UK").

device(#{
    zigbee_model: ["FWGU10Bulb02UK"],
    model: "FWGU10Bulb02UK",
    vendor: "Hive",
    description: "GU10 warm white",

    extend: [
        light(),
    ],
});
