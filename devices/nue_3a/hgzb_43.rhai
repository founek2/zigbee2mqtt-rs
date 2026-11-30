// Nue / 3A HGZB-43 — Smart light switch - 3 gang v2.0
// Port of the zigbee-herdsman-converters definition (src/devices/nue_3a.ts, "HGZB-43").

device(#{
    zigbee_model: ["FNB56-ZSW03LX2.0", "LXN-3S27LX1.0"],
    model: "HGZB-43",
    vendor: "Nue / 3A",
    description: "Smart light switch - 3 gang v2.0",

    extend: [
        device_endpoints(#{ endpoints: [["top", 1], ["center", 2], ["bottom", 3]] }),
        on_off(#{ endpoint_names: ["top", "center", "bottom"] }),
    ],
});
