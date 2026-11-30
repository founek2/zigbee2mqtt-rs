// Paulmann 500.48 — SmartHome Zigbee YourLED dim/switch controller max. 60 W
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "500.48").

device(#{
    zigbee_model: ["500.48"],
    model: "500.48",
    vendor: "Paulmann",
    description: "SmartHome Zigbee YourLED dim/switch controller max. 60 W",

    extend: [
        light(),
    ],
});
