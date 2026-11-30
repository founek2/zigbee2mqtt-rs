// Hive HV-GSCXZB279_HV-GSCXZB229_HV-GSCXZB229K — Active light, warm to cool white (E27 & B22)
// Port of the zigbee-herdsman-converters definition (src/devices/hive.ts, "HV-GSCXZB279_HV-GSCXZB229_HV-GSCXZB229K").

device(#{
    zigbee_model: ["TWBulb01UK"],
    model: "HV-GSCXZB279_HV-GSCXZB229_HV-GSCXZB229K",
    vendor: "Hive",
    description: "Active light, warm to cool white (E27 & B22)",

    extend: [
        light(#{ color_temp: #{  } }),
    ],
});
