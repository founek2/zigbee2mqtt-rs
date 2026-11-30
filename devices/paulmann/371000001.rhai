// Paulmann 371000001 — SmartHome led spot tuneable white
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "371000001").

device(#{
    zigbee_model: ["371000001"],
    model: "371000001",
    vendor: "Paulmann",
    description: "SmartHome led spot tuneable white",

    extend: [
        light(#{ color_temp: #{  } }),
    ],
});
