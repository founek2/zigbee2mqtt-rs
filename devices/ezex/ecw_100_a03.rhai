// eZEX ECW-100-A03 — Zigbee switch 3 gang
// Port of the zigbee-herdsman-converters definition (src/devices/ezex.ts, "ECW-100-A03").

device(#{
    zigbee_model: ["E220-KR3N0Z0-HA"],
    model: "ECW-100-A03",
    vendor: "eZEX",
    description: "Zigbee switch 3 gang",

    extend: [
        device_endpoints(#{ endpoints: [["top", 1], ["center", 2], ["bottom", 3]] }),
        on_off(#{ endpoint_names: ["top", "center", "bottom"] }),
    ],
});
