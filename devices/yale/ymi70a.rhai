// Yale YMI70A — Biometric digital lock
// Port of the zigbee-herdsman-converters definition (src/devices/yale.ts, "YMI70A").

device(#{
    zigbee_model: ["06e0152204"],
    model: "YMI70A",
    vendor: "Yale",
    description: "Biometric digital lock",

    extend: [
        battery(),
        lock(#{ pin_code_count: 100 }),
    ],
});
