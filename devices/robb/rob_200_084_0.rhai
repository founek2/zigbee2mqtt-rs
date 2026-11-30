// ROBB ROB_200-084-0 — 4-button wireless Zigbee switch (Black, dual button front)
// Port of the zigbee-herdsman-converters definition (src/devices/robb.ts, "ROB_200-084-0").

device(#{
    zigbee_model: ["ROB_200-084-0"],
    model: "ROB_200-084-0",
    vendor: "ROBB",
    description: "4-button wireless Zigbee switch (Black, dual button front)",

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3], ["4", 4]] }),
        battery(),
        commands_on_off(#{ endpoint_names: ["1", "2", "3", "4"] }),
        commands_level_ctrl(#{ endpoint_names: ["1", "2", "3", "4"] }),
    ],
});
