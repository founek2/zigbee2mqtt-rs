// ORVIBO T21W1Z — Smart light switch - 1 gang
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "T21W1Z").

import "local";

device(#{
    zigbee_model: ["095db3379e414477ba6c2f7e0c6aa026"],
    model: "T21W1Z",
    vendor: "ORVIBO",
    description: "Smart light switch - 1 gang",

    extend: [
        local::cluster_power_on_behavior(),
        local::switch_power_on_behavior(),
        on_off(#{ configure_reporting: false, power_on_behavior: false }),
    ],
});
