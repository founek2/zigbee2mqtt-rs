// Innr SP 220 — Smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "SP 220").

device(#{
    zigbee_model: ["SP 220"],
    model: "SP 220",
    vendor: "Innr",
    description: "Smart plug",
    ota: true,

    extend: [
        on_off(),
    ],
});
