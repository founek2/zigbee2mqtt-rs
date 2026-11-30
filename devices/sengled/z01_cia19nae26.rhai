// Sengled Z01-CIA19NAE26 — Element touch (A19)
// Port of the zigbee-herdsman-converters definition (src/devices/sengled.ts, "Z01-CIA19NAE26").

device(#{
    zigbee_model: ["Z01-CIA19NAE26"],
    model: "Z01-CIA19NAE26",
    vendor: "Sengled",
    description: "Element touch (A19)",
    ota: true,

    extend: [
        light(#{ effect: false, power_on_behavior: false }),
    ],
});
