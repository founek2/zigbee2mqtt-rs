// LELLKI JZ-ZB-003 — 3 gang switch
// Port of the zigbee-herdsman-converters definition (src/devices/lellki.ts, "JZ-ZB-003").

device(#{
    zigbee_model: ["JZ-ZB-003"],
    model: "JZ-ZB-003",
    vendor: "LELLKI",
    description: "3 gang switch",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["l3", 3]] }),
        on_off(#{ endpoint_names: ["l1", "l2", "l3"] }),
    ],
});
