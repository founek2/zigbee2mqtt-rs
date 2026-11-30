// Sunricher SR-ZG2803-G4-5C — 4 groups remote
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG2803-G4-5C").

device(#{
    zigbee_model: ["ZG2803-RGB-CCT"],
    model: "SR-ZG2803-G4-5C",
    vendor: "Sunricher",
    description: "4 groups remote",

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3], ["4", 4]] }),
        battery(),
        commands_on_off(#{ endpoint_names: ["1", "2", "3", "4"] }),
        commands_level_ctrl(#{ endpoint_names: ["1", "2", "3", "4"] }),
        commands_color_ctrl(#{ endpoint_names: ["1", "2", "3", "4"] }),
    ],
});
