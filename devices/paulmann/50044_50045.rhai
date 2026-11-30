// Paulmann 50044/50045 — SmartHome Zigbee Dimmer or LED-stripe
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "50044/50045").

device(#{
    zigbee_model: ["Dimmablelight"],
    model: "50044/50045",
    vendor: "Paulmann",
    description: "SmartHome Zigbee Dimmer or LED-stripe",

    extend: [
        light(),
    ],
});
