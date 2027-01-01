// Namron 4512792 — Simplify 1-2p relay (Zigbee / BT)
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4512792").

device(#{
    zigbee_model: ["4512792"],
    model: "4512792",
    vendor: "Namron",
    description: "Simplify 1-2p relay (Zigbee / BT)",
    version: "0.0.1",
    ota: true,

    extend: [
        on_off(),
        electricity_meter(#{ power: #{ multiplier: 1, divisor: 1 }, voltage: #{ multiplier: 1, divisor: 10 }, current: #{ multiplier: 1, divisor: 1000 }, energy: #{ multiplier: 1, divisor: 100 } }),
    ],
});
