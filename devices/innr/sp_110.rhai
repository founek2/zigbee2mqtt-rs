// Innr SP 110 — Smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "SP 110").

device(#{
    zigbee_model: ["SP 110"],
    model: "SP 110",
    vendor: "Innr",
    description: "Smart plug",
    ota: true,

    extend: [
        on_off(),
    ],
});
