// Sunricher SR-ZG2819S-DIM — Zigbee dim remote
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG2819S-DIM").

device(#{
    zigbee_model: ["ZG2819S-DIM"],
    model: "SR-ZG2819S-DIM",
    vendor: "Sunricher",
    description: "Zigbee dim remote",
    multi_endpoint: true,

    extend: [
        identify(),
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3], ["4", 4]] }),
        battery(),
        commands_on_off(#{ endpoint_names: ["1", "2", "3", "4"] }),
        commands_level_ctrl(#{ endpoint_names: ["1", "2", "3", "4"] }),
        commands_color_ctrl(#{ endpoint_names: ["1", "2", "3", "4"] }),
        commands_scenes(#{ endpoint_names: ["1", "2", "3", "4"] }),
    ],
});
