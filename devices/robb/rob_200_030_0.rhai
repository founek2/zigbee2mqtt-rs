// ROBB ROB_200-030-0 — Zigbee AC in wall switch 400W (2-wire) (push switch)
// Port of the zigbee-herdsman-converters definition (src/devices/robb.ts, "ROB_200-030-0").

device(#{
    zigbee_model: ["ROB_200-030-0"],
    model: "ROB_200-030-0",
    vendor: "ROBB",
    description: "Zigbee AC in wall switch 400W (2-wire) (push switch)",

    extend: [
        on_off(),
    ],
});
