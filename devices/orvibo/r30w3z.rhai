// ORVIBO R30W3Z — In-wall switch 3 gang
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "R30W3Z").

import "local";

device(#{
    zigbee_model: ["bbfed49c738948b989911f9f9f73d759"],
    model: "R30W3Z",
    vendor: "ORVIBO",
    description: "In-wall switch 3 gang",

    extend: [
        local::cluster_power_on_behavior(),
        local::switch_power_on_behavior(),
        device_endpoints(#{ endpoints: [["left", 1], ["center", 2], ["right", 3]] }),
        on_off(#{ configure_reporting: false, power_on_behavior: false, endpoint_names: ["left", "center", "right"] }),
    ],
});
