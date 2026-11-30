// Namron 4512768 — Zigbee 2 channel switch
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4512768").

device(#{
    zigbee_model: ["4512768"],
    model: "4512768",
    vendor: "Namron",
    description: "Zigbee 2 channel switch",
    ota: true,

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        on_off(#{ endpoint_names: ["l1", "l2"] }),
        electricity_meter(#{ endpoint_names: ["l1", "l2"] }),
    ],
});
