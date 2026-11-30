// Sengled E11-N13/E11-N13A/E11-N14/E11-N14A — Element extra bright (A19)
// Port of the zigbee-herdsman-converters definition (src/devices/sengled.ts, "E11-N13/E11-N13A/E11-N14/E11-N14A").

device(#{
    zigbee_model: ["E11-N13", "E11-N13A", "E11-N14", "E11-N14A"],
    model: "E11-N13/E11-N13A/E11-N14/E11-N14A",
    vendor: "Sengled",
    description: "Element extra bright (A19)",
    ota: true,

    extend: [
        light(#{ effect: false, power_on_behavior: false }),
    ],
});
