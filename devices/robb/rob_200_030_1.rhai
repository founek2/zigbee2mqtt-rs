// ROBB ROB_200-030-1 — Zigbee AC in wall switch 400W (2-wire) (normal switch)
// Port of the zigbee-herdsman-converters definition (src/devices/robb.ts, "ROB_200-030-1").

device(#{
    zigbee_model: ["ROB_200-030-1"],
    model: "ROB_200-030-1",
    vendor: "ROBB",
    description: "Zigbee AC in wall switch 400W (2-wire) (normal switch)",

    extend: [
        on_off(#{ power_on_behavior: false }),
    ],
});
