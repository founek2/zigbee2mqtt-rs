// Hive HV-GUCXZB5 — Active light, warm to cool white (GU10)
// Port of the zigbee-herdsman-converters definition (src/devices/hive.ts, "HV-GUCXZB5").

device(#{
    zigbee_model: ["TWGU10Bulb01UK"],
    model: "HV-GUCXZB5",
    vendor: "Hive",
    description: "Active light, warm to cool white (GU10)",

    extend: [
        light(#{ color_temp: #{  } }),
    ],
});
