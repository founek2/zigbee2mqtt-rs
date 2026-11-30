// Somfy 1871154 — Ysia 5 channel blinds remote
// Port of the zigbee-herdsman-converters definition (src/devices/somfy.ts, "1871154").

device(#{
    zigbee_model: ["Ysia 5 HP Zigbee"],
    model: "1871154",
    vendor: "Somfy",
    description: "Ysia 5 channel blinds remote",

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3], ["4", 4], ["5", 5], ["232", 232]] }),
        battery(),
        commands_on_off(#{ endpoint_names: ["1", "2", "3", "4", "5"] }),
        commands_window_covering(#{ endpoint_names: ["1", "2", "3", "4", "5"] }),
    ],
});
