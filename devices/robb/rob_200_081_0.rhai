// ROBB ROB_200-081-0 — 4-button wireless Zigbee switch
// Port of the zigbee-herdsman-converters definition (src/devices/robb.ts, "ROB_200-081-0").

device(#{
    zigbee_model: ["ROB_200-081-0"],
    model: "ROB_200-081-0",
    vendor: "ROBB",
    description: "4-button wireless Zigbee switch",

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3], ["4", 4]] }),
        battery(),
        commands_on_off(#{ endpoint_names: ["1", "2", "3", "4"] }),
        commands_level_ctrl(#{ endpoint_names: ["1", "2", "3", "4"] }),
    ],
});
