// ORVIBO T21W2Z — Smart light switch - 2 gang
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "T21W2Z").

import "local";

device(#{
    zigbee_model: ["074b3ffba5a045b7afd94c47079dd553"],
    model: "T21W2Z",
    vendor: "ORVIBO",
    description: "Smart light switch - 2 gang",

    extend: [
        local::cluster_power_on_behavior(),
        local::switch_power_on_behavior(),
        device_endpoints(#{ endpoints: [["top", 1], ["bottom", 2]] }),
        on_off(#{ configure_reporting: false, power_on_behavior: false, endpoint_names: ["top", "bottom"] }),
    ],
});
