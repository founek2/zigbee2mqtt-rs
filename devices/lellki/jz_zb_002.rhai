// LELLKI JZ-ZB-002 — 2 gang touch switch
// Port of the zigbee-herdsman-converters definition (src/devices/lellki.ts, "JZ-ZB-002").

device(#{
    zigbee_model: ["JZ-ZB-002"],
    model: "JZ-ZB-002",
    vendor: "LELLKI",
    description: "2 gang touch switch",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        on_off(#{ endpoint_names: ["l1", "l2"] }),
    ],
});
