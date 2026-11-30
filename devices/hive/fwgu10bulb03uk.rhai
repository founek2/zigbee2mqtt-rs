// Hive FWGU10Bulb03UK — GU10 warm white
// Port of the zigbee-herdsman-converters definition (src/devices/hive.ts, "FWGU10Bulb03UK").

device(#{
    zigbee_model: ["FWGU10Bulb03UK"],
    model: "FWGU10Bulb03UK",
    vendor: "Hive",
    description: "GU10 warm white",

    extend: [
        light(),
    ],
});
