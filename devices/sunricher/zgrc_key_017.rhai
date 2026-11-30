// Sunricher ZGRC-KEY-017 — 6-zone RGB+CCT remote
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "ZGRC-KEY-017").

device(#{
    zigbee_model: ["ZGRC-KEY-017"],
    model: "ZGRC-KEY-017",
    vendor: "Sunricher",
    description: "6-zone RGB+CCT remote",

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3], ["4", 4], ["5", 5], ["6", 6]] }),
        battery(),
        commands_on_off(#{ endpoint_names: ["1", "2", "3", "4", "5", "6"] }),
        commands_level_ctrl(#{ endpoint_names: ["1", "2", "3", "4", "5", "6"] }),
        commands_color_ctrl(#{ endpoint_names: ["1", "2", "3", "4", "5", "6"] }),
    ],
});
