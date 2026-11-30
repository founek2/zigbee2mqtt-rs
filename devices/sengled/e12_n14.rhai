// Sengled E12-N14 — Element Classic (BR30)
// Port of the zigbee-herdsman-converters definition (src/devices/sengled.ts, "E12-N14").

device(#{
    zigbee_model: ["E12-N14"],
    model: "E12-N14",
    vendor: "Sengled",
    description: "Element Classic (BR30)",
    ota: true,

    extend: [
        light(#{ effect: false, power_on_behavior: false }),
    ],
});
