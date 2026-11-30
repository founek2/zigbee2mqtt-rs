// Nue / 3A HGZB-4S — Smart light switch - 4 gang v2.0
// Port of the zigbee-herdsman-converters definition (src/devices/nue_3a.ts, "HGZB-4S").

device(#{
    zigbee_model: ["LXN-4S27LX1.0"],
    model: "HGZB-4S",
    vendor: "Nue / 3A",
    description: "Smart light switch - 4 gang v2.0",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["l3", 3], ["l4", 4]] }),
        on_off(#{ endpoint_names: ["l1", "l2", "l3", "l4"] }),
    ],
});
