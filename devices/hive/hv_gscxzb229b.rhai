// Hive HV-GSCXZB229B — Active light, warm to cool white (E27 & B22)
// Port of the zigbee-herdsman-converters definition (src/devices/hive.ts, "HV-GSCXZB229B").

device(#{
    zigbee_model: ["TWBulb02UK"],
    model: "HV-GSCXZB229B",
    vendor: "Hive",
    description: "Active light, warm to cool white (E27 & B22)",

    extend: [
        light(#{ color_temp: #{  } }),
    ],
});
