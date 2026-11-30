// Innr SP 222 — Smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "SP 222").

device(#{
    zigbee_model: ["SP 222"],
    model: "SP 222",
    vendor: "Innr",
    description: "Smart plug",
    ota: true,

    extend: [
        on_off(),
    ],
});
