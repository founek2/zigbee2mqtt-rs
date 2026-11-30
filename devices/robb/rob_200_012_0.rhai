// ROBB ROB_200-012-0 — Dual Zigbee AC phase-cut dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/robb.ts, "ROB_200-012-0").

device(#{
    zigbee_model: ["ROB_200-012-0"],
    model: "ROB_200-012-0",
    vendor: "ROBB",
    description: "Dual Zigbee AC phase-cut dimmer",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        light(#{ endpoint_names: ["l1", "l2"], configure_reporting: true }),
    ],
});
