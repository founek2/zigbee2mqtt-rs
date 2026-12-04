// eWeLink ZB-SW04 — Smart light switch - 4 gang
// Port of the zigbee-herdsman-converters definition (src/devices/ewelink.ts, "ZB-SW04").

device(#{
    zigbee_model: ["ZB-SW04"],
    model: "ZB-SW04",
    vendor: "eWeLink",
    description: "Smart light switch - 4 gang",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["l3", 3], ["l4", 4]] }),
        on_off(#{ endpoint_names: ["l1", "l2", "l3", "l4"], configure_reporting: false }),
        skip_default_response(),
    ],
});
