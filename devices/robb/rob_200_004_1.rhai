// ROBB ROB_200-004-1 — Zigbee AC phase-cut dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/robb.ts, "ROB_200-004-1").

device(#{
    zigbee_model: ["ROB_200-004-1"],
    model: "ROB_200-004-1",
    vendor: "ROBB",
    description: "Zigbee AC phase-cut dimmer",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
