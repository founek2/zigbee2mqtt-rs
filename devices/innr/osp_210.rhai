// Innr OSP 210 — Outdoor smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "OSP 210").

device(#{
    zigbee_model: ["OSP 210"],
    model: "OSP 210",
    vendor: "Innr",
    description: "Outdoor smart plug",
    ota: true,

    extend: [
        on_off(),
    ],
});
