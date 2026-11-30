// Paulmann 500.45 — SmartHome Zigbee Pendulum Light Aptare
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "500.45").

device(#{
    zigbee_model: ["500.45"],
    model: "500.45",
    vendor: "Paulmann",
    description: "SmartHome Zigbee Pendulum Light Aptare",

    extend: [
        light(),
    ],
});
