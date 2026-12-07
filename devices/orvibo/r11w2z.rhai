// ORVIBO R11W2Z — In wall switch - 2 gang
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "R11W2Z").

import "local";

device(#{
    zigbee_model: ["e0fc98cc88df4857847dc4ae73d80b9e"],
    model: "R11W2Z",
    vendor: "ORVIBO",
    description: "In wall switch - 2 gang",

    extend: [
        local::cluster_power_on_behavior(),
        local::switch_power_on_behavior(),
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        on_off(#{ configure_reporting: false, power_on_behavior: false, endpoint_names: ["l1", "l2"] }),
    ],
});
