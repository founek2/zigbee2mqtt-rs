// Sengled E11-U21U31 — Element touch (A19)
// Port of the zigbee-herdsman-converters definition (src/devices/sengled.ts, "E11-U21U31").

device(#{
    zigbee_model: ["E11-U21U31"],
    model: "E11-U21U31",
    vendor: "Sengled",
    description: "Element touch (A19)",
    ota: true,

    extend: [
        light(#{ effect: false, power_on_behavior: false }),
    ],
});
