// Innr OSP 240 — Outdoor smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/innr.ts, "OSP 240").

device(#{
    zigbee_model: ["OSP 240"],
    model: "OSP 240",
    vendor: "Innr",
    description: "Outdoor smart plug",
    ota: true,

    extend: [
        on_off(),
        electricity_meter(),
    ],
});
