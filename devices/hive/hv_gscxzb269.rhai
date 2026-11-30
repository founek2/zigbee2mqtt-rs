// Hive HV-GSCXZB269 — Active light cool to warm white (E26) 
// Port of the zigbee-herdsman-converters definition (src/devices/hive.ts, "HV-GSCXZB269").

device(#{
    zigbee_model: ["TWBulb01US"],
    model: "HV-GSCXZB269",
    vendor: "Hive",
    description: "Active light cool to warm white (E26) ",

    extend: [
        light(#{ color_temp: #{  } }),
    ],
});
