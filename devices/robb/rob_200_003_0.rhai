// ROBB ROB_200-003-0 — Zigbee AC in wall switch (push switch)
// Port of the zigbee-herdsman-converters definition (src/devices/robb.ts, "ROB_200-003-0").

device(#{
    zigbee_model: ["ROB_200-003-0"],
    model: "ROB_200-003-0",
    vendor: "ROBB",
    description: "Zigbee AC in wall switch (push switch)",

    extend: [
        on_off(),
    ],
});
