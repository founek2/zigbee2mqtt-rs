// Somfy 1800195 — Situo 4 channel blinds remote
// Port of the zigbee-herdsman-converters definition (src/devices/somfy.ts, "1800195").

device(#{
    zigbee_model: ["Situo 4 Zigbee"],
    model: "1800195",
    vendor: "Somfy",
    description: "Situo 4 channel blinds remote",

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3], ["4", 4], ["232", 232]] }),
        battery(),
        commands_on_off(#{ endpoint_names: ["1", "2", "3", "4"] }),
        commands_window_covering(#{ endpoint_names: ["1", "2", "3", "4"] }),
    ],
});
