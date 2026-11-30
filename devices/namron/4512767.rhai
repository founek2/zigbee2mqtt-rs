// Namron 4512767 — Zigbee smart plug 16A
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4512767").

device(#{
    zigbee_model: ["4512767"],
    model: "4512767",
    vendor: "Namron",
    description: "Zigbee smart plug 16A",
    ota: true,

    extend: [
        on_off(),
        electricity_meter(),
    ],
});
