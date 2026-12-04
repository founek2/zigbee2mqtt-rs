// Sercomm SZ-ESW02N-CZ3 — Telstra smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/sercomm.ts, "SZ-ESW02N-CZ3").

device(#{
    zigbee_model: ["SZ-ESW02N-CZ3"],
    model: "SZ-ESW02N-CZ3",
    vendor: "Sercomm",
    description: "Telstra smart plug",

    extend: [
        on_off(#{ power_on_behavior: false }),
        electricity_meter(#{ cluster: "metering" }),
    ],
});
