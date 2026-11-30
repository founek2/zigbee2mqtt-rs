// Hive HALIGHTDIMWWB22 — Active smart bulb white LED (B22)
// Port of the zigbee-herdsman-converters definition (src/devices/hive.ts, "HALIGHTDIMWWB22").

device(#{
    zigbee_model: ["FWBulb02UK"],
    model: "HALIGHTDIMWWB22",
    vendor: "Hive",
    description: "Active smart bulb white LED (B22)",

    extend: [
        light(),
    ],
});
