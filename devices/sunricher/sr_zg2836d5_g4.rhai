// Sunricher SR-ZG2836D5-G4 — Zigbee smart remote
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG2836D5-G4").

device(#{
    zigbee_model: ["HK-ZRC-K5&RS-TL-G"],
    model: "SR-ZG2836D5-G4",
    vendor: "Sunricher",
    description: "Zigbee smart remote",
    multi_endpoint: true,

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3], ["4", 4]] }),
        battery(),
        commands_on_off(#{ endpoint_names: ["1", "2", "3", "4"] }),
        commands_level_ctrl(#{ endpoint_names: ["1", "2", "3", "4"] }),
        commands_color_ctrl(#{ endpoint_names: ["1", "2", "3", "4"] }),
        commands_scenes(#{ endpoint_names: ["1", "2", "3", "4"] }),
    ],
});
