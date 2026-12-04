// eWeLink ZB-SW03 — Smart light switch - 3 gang
// Port of the zigbee-herdsman-converters definition (src/devices/ewelink.ts, "ZB-SW03").

device(#{
    zigbee_model: ["ZB-SW03"],
    model: "ZB-SW03",
    vendor: "eWeLink",
    description: "Smart light switch - 3 gang",

    extend: [
        device_endpoints(#{ endpoints: [["left", 1], ["center", 2], ["right", 3]] }),
        on_off(#{ endpoint_names: ["left", "center", "right"], configure_reporting: false }),
        skip_default_response(),
    ],
});
