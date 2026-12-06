// OWON SLC611 — Zigbee smart switch with power metering
// Port of the zigbee-herdsman-converters definition (src/devices/owon.ts, "SLC611").

device(#{
    zigbee_model: ["SLC611"],
    model: "SLC611",
    vendor: "OWON",
    description: "Zigbee smart switch with power metering",

    extend: [
        on_off(),
        electricity_meter(#{ power_factor: true, power: #{ cluster: "metering", divisor: 1, multiplier: 1 }, voltage: #{ divisor: 10, multiplier: 1 }, current: #{ divisor: 1000, multiplier: 1 } }),
        force_power_source("Mains (single phase)"),
    ],
});
