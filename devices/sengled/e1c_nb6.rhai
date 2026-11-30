// Sengled E1C-NB6 — Smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/sengled.ts, "E1C-NB6").

device(#{
    zigbee_model: ["E1C-NB6"],
    model: "E1C-NB6",
    vendor: "Sengled",
    description: "Smart plug",
    ota: true,

    extend: [
        on_off(),
    ],
});
