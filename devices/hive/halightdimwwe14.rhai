// Hive HALIGHTDIMWWE14 — Active smart bulb white LED (E14)
// Port of the zigbee-herdsman-converters definition (src/devices/hive.ts, "HALIGHTDIMWWE14").

device(#{
    zigbee_model: ["FWCLBulb01UK"],
    model: "HALIGHTDIMWWE14",
    vendor: "Hive",
    description: "Active smart bulb white LED (E14)",

    extend: [
        light(),
    ],
});
