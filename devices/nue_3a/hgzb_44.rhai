// Nue / 3A HGZB-44 — Smart light switch - 4 gang v2.0
// Port of the zigbee-herdsman-converters definition (src/devices/nue_3a.ts, "HGZB-44").

device(#{
    zigbee_model: ["FB56+ZSW1JKJ2.7"],
    model: "HGZB-44",
    vendor: "Nue / 3A",
    description: "Smart light switch - 4 gang v2.0",

    extend: [
        device_endpoints(#{ endpoints: [["top_left", 16], ["top_right", 17], ["bottom_right", 18], ["bottom_left", 19]] }),
        on_off(#{ endpoint_names: ["top_left", "top_right", "bottom_right", "bottom_left"] }),
    ],
});
