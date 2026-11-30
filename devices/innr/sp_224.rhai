// Innr SP 224 — Smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "SP 224").

device(#{
    zigbee_model: ["SP 224"],
    model: "SP 224",
    vendor: "Innr",
    description: "Smart plug",
    ota: true,

    extend: [
        on_off(),
    ],
});
