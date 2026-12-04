// eWeLink ZB-SW05 — Smart light switch - 5 gang
// Port of the zigbee-herdsman-converters definition (src/devices/ewelink.ts, "ZB-SW05").

device(#{
    zigbee_model: ["ZB-SW05"],
    model: "ZB-SW05",
    vendor: "eWeLink",
    description: "Smart light switch - 5 gang",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["l3", 3], ["l4", 4], ["l5", 5]] }),
        on_off(#{ endpoint_names: ["l1", "l2", "l3", "l4", "l5"], configure_reporting: false }),
        skip_default_response(),
    ],
});
