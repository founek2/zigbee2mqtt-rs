// ROBB ROB_200-011-0 — Zigbee AC phase-cut dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/robb.ts, "ROB_200-011-0").

device(#{
    zigbee_model: ["ROB_200-011-0"],
    model: "ROB_200-011-0",
    vendor: "ROBB",
    description: "Zigbee AC phase-cut dimmer",

    extend: [
        light(#{ configure_reporting: true }),
        electricity_meter(#{ current: #{ divisor: 1000 }, voltage: #{ divisor: 10 }, power: #{ divisor: 10 } }),
    ],
});
