// ORVIBO T18W3Z — Neutral smart switch 3 gang
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "T18W3Z").

import "local";

device(#{
    zigbee_model: ["31c989b65ebb45beaf3b67b1361d3965"],
    model: "T18W3Z",
    vendor: "ORVIBO",
    description: "Neutral smart switch 3 gang",

    extend: [
        local::cluster_power_on_behavior(),
        local::switch_power_on_behavior(),
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["l3", 3]] }),
        on_off(#{ configure_reporting: false, power_on_behavior: false, endpoint_names: ["l1", "l2", "l3"] }),
    ],
});
