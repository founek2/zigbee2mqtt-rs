// LDS FWBulb03UK — Hive Smart Light Bulb E27 Dimmable
// Port of the zigbee-herdsman-converters definition (src/devices/lds.ts, "FWBulb03UK").

device(#{
    zigbee_model: ["FWBulb03UK"],
    model: "FWBulb03UK",
    vendor: "LDS",
    description: "Hive Smart Light Bulb E27 Dimmable",

    extend: [
        light(),
    ],
});
