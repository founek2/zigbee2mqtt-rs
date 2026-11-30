// ORVIBO RL804QZB — Multi-functional 3 gang relay
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "RL804QZB").

device(#{
    zigbee_model: ["82c167c95ed746cdbd21d6817f72c593", "8762413da99140cbb809195ff40f8c51"],
    model: "RL804QZB",
    vendor: "ORVIBO",
    description: "Multi-functional 3 gang relay",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["l3", 3]] }),
        on_off(#{ endpoint_names: ["l1", "l2", "l3"], configure_reporting: false }),
    ],
});
