// Hive HV-CE14CXZB6 — Active light, warm to cool white (E14)
// Port of the zigbee-herdsman-converters definition (src/devices/hive.ts, "HV-CE14CXZB6").

device(#{
    zigbee_model: ["TWCLBulb01UK"],
    model: "HV-CE14CXZB6",
    vendor: "Hive",
    description: "Active light, warm to cool white (E14)",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] } }),
    ],
});
