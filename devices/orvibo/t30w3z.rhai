// ORVIBO T30W3Z — Smart light switch - 3 gang
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "T30W3Z").

import "local";

device(#{
    zigbee_model: ["9f76c9f31b4c4a499e3aca0977ac4494", "6fd24c0f58a04c848fea837aaa7d6e0f"],
    model: "T30W3Z",
    vendor: "ORVIBO",
    description: "Smart light switch - 3 gang",

    extend: [
        local::cluster_power_on_behavior(),
        local::switch_power_on_behavior(),
        device_endpoints(#{ endpoints: [["top", 1], ["center", 2], ["bottom", 3]] }),
        on_off(#{ configure_reporting: false, power_on_behavior: false, endpoint_names: ["top", "center", "bottom"] }),
    ],
});
