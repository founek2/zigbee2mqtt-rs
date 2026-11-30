// Sengled E11-G23/E11-G33 — Element classic (A60)
// Port of the zigbee-herdsman-converters definition (src/devices/sengled.ts, "E11-G23/E11-G33").

device(#{
    zigbee_model: ["E11-G23", "E11-G33"],
    model: "E11-G23/E11-G33",
    vendor: "Sengled",
    description: "Element classic (A60)",
    ota: true,

    extend: [
        light(#{ effect: false, power_on_behavior: false }),
    ],
});
