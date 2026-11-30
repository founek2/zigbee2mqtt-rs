// Namron 4512766 — Zigbee smart plug 16A
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4512766").

device(#{
    zigbee_model: ["4512766"],
    model: "4512766",
    vendor: "Namron",
    description: "Zigbee smart plug 16A",
    ota: true,

    extend: [
        on_off(),
        electricity_meter(),
    ],
});
