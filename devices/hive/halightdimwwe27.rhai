// Hive HALIGHTDIMWWE27 — Active smart bulb white LED (E27)
// Port of the zigbee-herdsman-converters definition (src/devices/hive.ts, "HALIGHTDIMWWE27").

device(#{
    zigbee_model: ["FWBulb01"],
    model: "HALIGHTDIMWWE27",
    vendor: "Hive",
    description: "Active smart bulb white LED (E27)",

    extend: [
        light(#{ power_on_behavior: false }),
    ],
});
