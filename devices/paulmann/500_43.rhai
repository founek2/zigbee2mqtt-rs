// Paulmann 500.43 — SmartHome controller (Relay)
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "500.43").

device(#{
    zigbee_model: ["500.43"],
    model: "500.43",
    vendor: "Paulmann",
    description: "SmartHome controller (Relay)",

    extend: [
        on_off(#{ power_on_behavior: false }),
    ],
});
