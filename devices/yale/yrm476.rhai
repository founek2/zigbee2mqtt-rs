// Yale YRM476 — Assure lock
// Port of the zigbee-herdsman-converters definition (src/devices/yale.ts, "YRM476").

device(#{
    zigbee_model: ["YRM476 TS BLE"],
    model: "YRM476",
    vendor: "Yale",
    description: "Assure lock",

    extend: [
        battery(),
        lock(#{ pin_code_count: 250 }),
    ],
});
