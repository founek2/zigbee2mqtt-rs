// SONOFF BASICZBR3 — Zigbee smart switch
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).

device(#{
    zigbee_model: ["BASICZBR3"],
    model: "BASICZBR3",
    vendor: "SONOFF",
    description: "Zigbee smart switch",
    extend: [
        // configureReporting fails for this device
        on_off(#{ power_on_behavior: false, skip_duplicate_transaction: true, configure_reporting: false }),
    ],
});
