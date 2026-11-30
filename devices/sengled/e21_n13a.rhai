// Sengled E21-N13A — Smart LED (A19)
// Port of the zigbee-herdsman-converters definition (src/devices/sengled.ts, "E21-N13A").

device(#{
    zigbee_model: ["E21-N13A"],
    model: "E21-N13A",
    vendor: "Sengled",
    description: "Smart LED (A19)",
    ota: true,

    extend: [
        light(#{ effect: false, power_on_behavior: false }),
    ],
});
