// ORVIBO CM10ZW — Multi-functional 3 gang relay
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "CM10ZW").

device(#{
    zigbee_model: ["396483ce8b3f4e0d8e9d79079a35a420"],
    model: "CM10ZW",
    vendor: "ORVIBO",
    description: "Multi-functional 3 gang relay",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["l3", 3]] }),
        on_off(#{ endpoint_names: ["l1", "l2", "l3"] }),
    ],
});
