// Lupus 12127 — 2 channel relay
// Port of the zigbee-herdsman-converters definition (src/devices/lupus.ts, "12127").

device(#{
    zigbee_model: ["PRS3CH2_00.00.05.10TC", "PRS3CH2_00.00.05.11TC", "PRS3CH2_00.00.05.12TC"],
    model: "12127",
    vendor: "Lupus",
    description: "2 channel relay",
    ota: true,

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        on_off(#{ endpoint_names: ["l1", "l2"], power_on_behavior: false }),
    ],
});
